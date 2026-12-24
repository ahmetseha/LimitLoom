use std::time::Duration;

use jiff::{SignedDuration, Timestamp, tz::TimeZone};

use super::contract::*;
use super::engine::{Effect, Engine};
use super::ports::*;
use crate::domain::measurement::Incomparable;
use crate::domain::preferences::{Preferences, QuietHours, Thresholds};
use crate::domain::quota::{Bucket, Percent, QuotaWindow, Risk, WindowSlot, WindowState};

const T0: i64 = 1_893_456_000; // 2030-01-01T00:00:00Z
const FIVE_HOURS: i64 = 18_000;

struct World {
    engine: Engine,
    now: Moment,
    notifications: Vec<Vec<AlertItem>>,
    connects: usize,
    reads: usize,
    run: u64,
}

fn descriptor(id: &str, kind: SourceKind) -> ProviderDescriptor {
    ProviderDescriptor {
        id: id.into(),
        kind,
        method: match kind {
            SourceKind::Pull => ConnectionMethod::LocalCli,
            SourceKind::Event => ConnectionMethod::StatusLine,
        },
        can_sign_in: kind == SourceKind::Pull,
        main_bucket_id: Some("main".into()),
        slow: false,
    }
}

fn stored(alerts_enabled: bool) -> StoredData {
    StoredData {
        preferences: Preferences {
            alerts_enabled,
            ..Preferences::default()
        },
        ..StoredData::default()
    }
}

impl World {
    fn new() -> Self {
        Self::with(stored(true))
    }

    fn with(data: StoredData) -> Self {
        let providers = vec![
            (descriptor("pull", SourceKind::Pull), true),
            (descriptor("event", SourceKind::Event), true),
        ];
        Self {
            engine: Engine::new(
                providers,
                data,
                StorageHealth::Ok,
                "tr-TR".into(),
                Box::new(|| 0.0),
            ),
            now: Moment {
                utc: Timestamp::from_second(T0).unwrap(),
                mono: Duration::from_secs(1_000),
            },
            notifications: Vec::new(),
            connects: 0,
            reads: 0,
            run: 0,
        }
    }

    fn connected(id: &str) -> Self {
        let mut world = Self::new();
        world.enable(id, true);
        world
    }

    fn apply(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Connect { run, .. } => {
                    self.connects += 1;
                    self.run = run;
                }
                Effect::RequestReading { .. } => self.reads += 1,
                Effect::Notify(items) => self.notifications.push(items),
                _ => {}
            }
        }
    }

    fn enable(&mut self, id: &str, enabled: bool) {
        let record = self.engine.plan_connection(id, enabled).unwrap();
        let effects = self.engine.apply_connection(record, self.now);
        self.apply(effects);
    }

    fn advance(&mut self, seconds: u64) {
        self.now.mono += Duration::from_secs(seconds);
        self.now.utc += SignedDuration::from_secs(seconds as i64);
        self.settle();
    }

    fn settle(&mut self) {
        let mut effects = self.engine.tick(self.now);
        effects.extend(self.engine.flush_alerts(self.now, &TimeZone::UTC));
        self.apply(effects);
    }

    fn send(&mut self, id: &str, event: SourceEvent) {
        self.send_from(id, self.run, event);
    }

    fn send_from(&mut self, id: &str, run: u64, event: SourceEvent) {
        let effects = self.engine.handle(id, run, event, self.now, &TimeZone::UTC);
        self.apply(effects);
    }

    fn window(&self, used: f64, reset: i64) -> QuotaWindow {
        QuotaWindow {
            slot: WindowSlot::Primary,
            duration_seconds: Some(FIVE_HOURS),
            percent: Percent::Used(used),
            reset_at: Timestamp::from_second(T0 + reset).ok(),
            observed_at: self.now.utc,
        }
    }

    fn bucket(&self, id: &str, used: f64) -> Bucket {
        Bucket {
            id: id.into(),
            title: None,
            plan: None,
            windows: vec![self.window(used, FIVE_HOURS)],
        }
    }

    fn report(&mut self, id: &str, used: f64) {
        let bucket = self.bucket("main", used);
        self.send(id, SourceEvent::Reading(vec![bucket]));
    }

    fn provider(&self, id: &str) -> ProviderView {
        let view = self.engine.view(self.now);
        view.providers
            .into_iter()
            .find(|provider| provider.descriptor.id == id)
            .unwrap()
    }

    fn first_window(&self, id: &str) -> WindowView {
        self.provider(id).buckets[0].windows[0].clone()
    }
}

fn failure(code: IssueCode, alive: bool) -> SourceEvent {
    SourceEvent::Failed(SourceFailure {
        code,
        retry_after: None,
        alive,
    })
}

#[test]
fn nothing_runs_before_the_user_enables_a_source() {
    let mut world = World::new();
    world.engine.set_panel_visible(true, world.now);
    world.advance(3_600);
    assert_eq!((world.connects, world.reads), (0, 0));
    assert_eq!(world.provider("pull").status, ConnectionStatus::Disabled);
    assert!(world.provider("pull").buckets.is_empty());
}

#[test]
fn ten_refreshes_share_one_reading_and_respect_the_cooldown() {
    let mut world = World::connected("pull");
    for _ in 0..10 {
        let effects = world.engine.refresh("pull", world.now).unwrap();
        world.apply(effects);
    }
    assert_eq!((world.connects, world.reads), (1, 1));
    world.report("pull", 24.0);
    assert_eq!(
        world.engine.refresh("pull", world.now),
        Err(AppErrorCode::RefreshTooSoon)
    );
    assert!(!world.provider("pull").can_refresh);
    world.advance(15);
    assert!(world.provider("pull").can_refresh);
    assert_eq!(world.engine.refresh("pull", world.now).unwrap().len(), 1);
}

#[test]
fn refresh_interval_follows_panel_visibility() {
    let mut world = World::connected("pull");
    world.report("pull", 24.0);
    world.advance(299);
    assert_eq!(world.reads, 1);
    world.advance(1);
    assert_eq!(world.reads, 2);
    world.report("pull", 24.0);
    world.advance(59);
    let effects = world.engine.set_panel_visible(true, world.now);
    world.apply(effects);
    assert_eq!(world.reads, 2);
    world.advance(1);
    assert_eq!(world.reads, 3);
}

#[test]
fn standby_and_clock_changes_cause_one_reading_only() {
    let mut world = World::connected("pull");
    world.report("pull", 24.0);
    world.advance(8 * 3_600);
    assert_eq!(world.reads, 2);
    assert_eq!(world.first_window("pull").state, WindowState::ResetPending);
    world.settle();
    world.settle();
    assert_eq!(world.reads, 2);

    // Moving the clock back must not make an old reading look fresh.
    let mut world = World::connected("pull");
    world.report("pull", 24.0);
    world.now.utc -= SignedDuration::from_hours(5);
    world.now.mono += Duration::from_secs(601);
    assert_eq!(world.first_window("pull").state, WindowState::Stale);
}

#[test]
fn failures_back_off_and_keep_the_last_reading_as_stale() {
    let mut world = World::connected("pull");
    world.report("pull", 24.0);
    world.advance(300);
    let mut waits = Vec::new();
    for _ in 0..6 {
        world.send("pull", failure(IssueCode::ProviderUnavailable, true));
        let reads = world.reads;
        let mut waited = 0;
        while world.reads == reads {
            world.advance(5);
            waited += 5;
        }
        waits.push(waited);
    }
    assert_eq!(waits, [30, 60, 120, 300, 900, 900]);
    assert_eq!(world.connects, 1);

    world.now.utc = Timestamp::from_second(T0 + 600).unwrap();
    let window = world.first_window("pull");
    assert_eq!(
        (window.state, window.used_percent),
        (WindowState::Stale, Some(24.0))
    );
    assert_eq!(window.risk, None);
    let provider = world.provider("pull");
    assert!(provider.last_attempt_at > provider.last_success_at);

    world.report("pull", 25.0);
    assert_eq!(world.provider("pull").issue, None);
}

#[test]
fn a_requested_pause_is_longer_than_backoff_and_blocks_the_button() {
    let mut world = World::connected("pull");
    world.send(
        "pull",
        SourceEvent::Failed(SourceFailure {
            code: IssueCode::ProviderUnavailable,
            retry_after: Some(Duration::from_secs(400)),
            alive: true,
        }),
    );
    world.advance(399);
    assert_eq!(world.reads, 1);
    assert!(!world.provider("pull").can_refresh);
    world.advance(1);
    assert_eq!(world.reads, 2);
}

#[test]
fn an_unanswered_reading_times_out_and_restarts_the_source() {
    let mut world = World::connected("pull");
    let first_run = world.run;
    world.advance(15);
    let issue = world.provider("pull").issue.unwrap();
    assert_eq!(issue.code, IssueCode::Timeout);
    world.advance(30);
    assert_eq!(world.connects, 2);
    let late = world.bucket("main", 99.0);
    world.send_from("pull", first_run, SourceEvent::Reading(vec![late]));
    assert!(world.provider("pull").buckets.is_empty());
}

#[test]
fn sign_in_problems_wait_for_the_user_and_drop_old_numbers() {
    let mut world = World::connected("pull");
    world.report("pull", 24.0);
    world.advance(300);
    world.send("pull", failure(IssueCode::SignInRequired, false));
    let provider = world.provider("pull");
    assert_eq!(provider.status, ConnectionStatus::NeedsSignIn);
    assert!(provider.buckets.is_empty());
    assert!(!provider.issue.unwrap().retries_automatically);
    world.advance(7_200);
    assert_eq!(world.reads, 2);
    let effects = world.engine.refresh("pull", world.now).unwrap();
    world.apply(effects);
    assert_eq!((world.connects, world.reads), (2, 3));
}

#[test]
fn a_disabled_source_cannot_come_back_through_a_late_answer() {
    let mut world = World::connected("pull");
    world.report("pull", 50.0);
    let late = world.bucket("main", 99.0);
    world.enable("pull", false);
    world.send("pull", SourceEvent::Reading(vec![late.clone()]));
    world.advance(10);
    assert!(world.provider("pull").buckets.is_empty());
    assert!(world.notifications.is_empty());
    assert!(world.engine.persistent_alerts().is_empty());

    let old_run = world.run;
    world.enable("pull", true);
    world.send_from("pull", old_run, SourceEvent::Reading(vec![late]));
    assert!(world.provider("pull").buckets.is_empty());
}

#[test]
fn one_failing_source_leaves_the_other_alone() {
    let mut world = World::connected("pull");
    world.report("pull", 24.0);
    world.enable("event", true);
    world.send("event", failure(IssueCode::BridgeUnavailable, false));
    assert_eq!(world.provider("event").status, ConnectionStatus::Error);
    assert_eq!(world.first_window("pull").state, WindowState::Observed);
    assert!(world.provider("pull").issue.is_none());
}

#[test]
fn a_passed_reset_affects_one_window_and_is_never_assumed_full() {
    let mut world = World::connected("pull");
    let mut bucket = world.bucket("main", 24.0);
    bucket.windows[0].reset_at = Timestamp::from_second(T0 + 120).ok();
    let mut weekly = world.window(36.0, 600_000);
    weekly.slot = WindowSlot::Secondary;
    bucket.windows.push(weekly);
    world.send("pull", SourceEvent::Reading(vec![bucket.clone()]));

    world.advance(121);
    let windows = world.provider("pull").buckets[0].windows.clone();
    assert_eq!(windows[0].state, WindowState::ResetPending);
    assert_eq!((windows[0].used_percent, windows[0].risk), (None, None));
    assert_eq!(windows[1].remaining_percent, Some(64.0));

    world.advance(2);
    assert_eq!(world.reads, 2);
    // The provider repeats the passed reset. That must not start a fast loop.
    world.send("pull", SourceEvent::Reading(vec![bucket]));
    world.advance(200);
    assert_eq!(world.reads, 2);
    world.advance(100);
    assert_eq!(world.reads, 3);
}

#[test]
fn partial_updates_keep_other_groups_and_beat_an_older_answer() {
    let mut world = World::connected("pull");
    let groups = vec![world.bucket("main", 24.0), world.bucket("other", 10.0)];
    world.send("pull", SourceEvent::Reading(groups.clone()));
    world.advance(300);
    assert_eq!(world.provider("pull").operation, Operation::Refreshing);

    let update = world.bucket("main", 40.0);
    world.send("pull", SourceEvent::Partial(update));
    assert_eq!(world.provider("pull").buckets.len(), 2);
    world.send("pull", SourceEvent::Reading(groups));
    assert_eq!(world.first_window("pull").used_percent, Some(40.0));
    // The mixed state is confirmed by one more complete reading.
    world.advance(15);
    assert_eq!(world.reads, 3);

    let unknown = world.bucket("new", 1.0);
    let single = vec![world.bucket("main", 41.0)];
    world.send("pull", SourceEvent::Reading(single));
    assert_eq!(world.provider("pull").buckets.len(), 1);
    world.send("pull", SourceEvent::Partial(unknown));
    assert_eq!(world.provider("pull").buckets.len(), 1);
    world.advance(15);
    assert_eq!(world.reads, 4);
}

#[test]
fn identity_change_cuts_alerts_and_measurement() {
    let mut world = World::connected("pull");
    world.report("pull", 24.0);
    world.engine.start_measurement(world.now).unwrap();
    world.send("pull", SourceEvent::IdentityChanged);
    assert!(world.provider("pull").buckets.is_empty());
    world.advance(15);
    assert_eq!(world.connects, 2);
    world.report("pull", 99.0);
    world.advance(3);
    let row = &world.engine.view(world.now).measurement.rows[0];
    assert_eq!(row.problem, Some(Incomparable::ConnectionChanged));
    assert!(world.notifications.is_empty());
}

#[test]
fn alerts_announce_each_level_once_and_survive_a_restart() {
    let mut world = World::connected("pull");
    for used in [75.0, 96.0, 97.0] {
        world.report("pull", used);
        world.advance(20);
    }
    let record = world.engine.plan_connection("pull", true).unwrap();
    let data = StoredData {
        connections: vec![record],
        alerts: world.engine.persistent_alerts(),
        ..stored(true)
    };
    assert_eq!(world.notifications.len(), 1);
    assert_eq!(world.notifications[0][0].risk, Risk::Critical);

    let mut restarted = World::with(data);
    restarted.settle();
    restarted.report("pull", 97.0);
    restarted.advance(20);
    assert!(restarted.notifications.is_empty());
    restarted.report("pull", 100.0);
    restarted.advance(20);
    restarted.report("pull", 100.0);
    restarted.advance(20);
    assert_eq!(restarted.notifications.len(), 1);
    assert_eq!(restarted.notifications[0][0].risk, Risk::Exhausted);
}

#[test]
fn a_critical_first_reading_is_visible_but_silent() {
    let mut world = World::connected("pull");
    world.report("pull", 96.0);
    world.advance(5);
    assert_eq!(world.first_window("pull").risk, Some(Risk::Critical));
    assert!(world.notifications.is_empty());
}

#[test]
fn simultaneous_transitions_become_one_notification() {
    let mut world = World::connected("pull");
    let groups = |world: &World, used| vec![world.bucket("main", used), world.bucket("b", used)];
    let before = groups(&world, 10.0);
    world.send("pull", SourceEvent::Reading(before));
    let after = groups(&world, 97.0);
    world.send("pull", SourceEvent::Reading(after));
    world.advance(2);
    assert_eq!(world.notifications.len(), 1);
    assert_eq!(world.notifications[0].len(), 2);
}

#[test]
fn quiet_hours_and_new_thresholds_do_not_pile_up_alerts() {
    let mut world = World::connected("pull");
    let quiet = Preferences {
        quiet_hours: QuietHours {
            enabled: true,
            start_minute: 23 * 60,
            end_minute: 60,
        },
        ..stored(true).preferences
    };
    world.engine.apply_preferences(quiet, 1, world.now);
    world.report("pull", 50.0);
    world.report("pull", 96.0);
    world.advance(2);
    assert!(world.notifications.is_empty());

    let changed = Preferences {
        thresholds: Thresholds {
            low: 60.0,
            critical: 1.0,
        },
        ..stored(true).preferences
    };
    world.engine.apply_preferences(changed, 2, world.now);
    world.report("pull", 96.5);
    world.advance(5);
    assert!(world.notifications.is_empty());
    world.report("pull", 99.5);
    world.advance(5);
    assert_eq!(world.notifications.len(), 1);
}

#[test]
fn measurement_reports_points_then_explains_a_new_period() {
    let mut world = World::connected("pull");
    assert_eq!(
        world.engine.start_measurement(world.now),
        Err(AppErrorCode::NothingToMeasure)
    );
    world.report("pull", 24.0);
    world.engine.start_measurement(world.now).unwrap();
    let row = |world: &World| world.engine.view(world.now).measurement.rows[0].clone();
    assert_eq!(row(&world).problem, Some(Incomparable::NoNewReading));

    world.advance(60);
    world.report("pull", 31.0);
    assert_eq!(row(&world).delta_points, Some(7.0));

    let mut renewed = world.bucket("main", 1.0);
    renewed.windows[0] = world.window(1.0, 2 * FIVE_HOURS);
    world.send("pull", SourceEvent::Reading(vec![renewed]));
    assert_eq!(row(&world).problem, Some(Incomparable::PeriodChanged));

    world.engine.finish_measurement(world.now);
    world.advance(600);
    let measurement = world.engine.view(world.now).measurement;
    assert_eq!(measurement.phase, MeasurementPhase::Finished);
    assert_eq!(measurement.elapsed_ms, 60_000);
}

#[test]
fn event_sources_wait_and_never_gain_freshness_from_repetition() {
    let mut world = World::connected("event");
    world.send("event", SourceEvent::Waiting);
    assert_eq!(
        world.provider("event").status,
        ConnectionStatus::SetupRequired
    );
    let seen = world.bucket("main", 40.0);
    world.send("event", SourceEvent::Reading(vec![seen.clone()]));
    world.advance(601);
    assert_eq!(world.reads, 1, "event sources are not polled");
    world.send("event", SourceEvent::Reading(vec![seen]));
    let window = world.first_window("event");
    assert_eq!(window.state, WindowState::Stale);
    assert_eq!(
        world.provider("event").last_success_at,
        Some(window.observed_at)
    );
}

#[test]
fn an_older_session_cannot_lower_usage_within_a_period() {
    let mut world = World::connected("event");
    world.report("event", 40.0);
    world.engine.start_measurement(world.now).unwrap();
    world.advance(30);
    world.report("event", 20.0);
    assert_eq!(world.first_window("event").used_percent, Some(40.0));
    let row = world.engine.view(world.now).measurement.rows[0].clone();
    assert_eq!(row.problem, Some(Incomparable::WentBackwards));
    assert!(row.local_stream);
}

#[test]
fn provider_order_follows_the_preference_and_unknown_ids_are_harmless() {
    let mut world = World::new();
    let preferences = Preferences {
        provider_order: vec!["gone".into(), "event".into()],
        ..Preferences::default()
    };
    world.engine.apply_preferences(preferences, 1, world.now);
    let ids: Vec<_> = world
        .engine
        .view(world.now)
        .providers
        .into_iter()
        .map(|provider| provider.descriptor.id)
        .collect();
    assert_eq!(ids, ["event", "pull"]);
}

#[test]
fn slow_sources_are_asked_less_often_and_get_more_time() {
    let mut slow = descriptor("slow", SourceKind::Pull);
    slow.slow = true;
    let mut world = World::connected("pull");
    world.engine = Engine::new(
        vec![(slow, true)],
        StoredData::default(),
        StorageHealth::Ok,
        "en".into(),
        Box::new(|| 0.0),
    );
    world.reads = 0;
    world.enable("slow", true);
    world.engine.set_panel_visible(true, world.now);
    world.advance(39);
    assert_eq!(world.provider("slow").issue, None);
    world.report("slow", 10.0);
    let reads = world.reads;
    world.advance(200);
    assert_eq!(world.reads, reads);
    world.advance(100);
    assert_eq!(world.reads, reads + 1);
    world.advance(40);
    let issue = world.provider("slow").issue.unwrap();
    assert_eq!(issue.code, IssueCode::Timeout);
}

/// Maintenance experiment: an unusual provider needs no special case.
#[test]
fn an_unfamiliar_provider_fits_the_same_contract() {
    let mut world = World::connected("pull");
    let groups = ["zeta", "main", "alpha"].map(|id| {
        let mut bucket = world.bucket(id, 12.5);
        bucket.title = Some("‹Δ› Kota / Überlauf 額度".into());
        bucket.windows[0].duration_seconds = Some(900);
        bucket.windows[0].reset_at = None;
        bucket
    });
    world.send("pull", SourceEvent::Reading(groups.into()));
    let provider = world.provider("pull");
    let ids: Vec<_> = provider.buckets.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["main", "alpha", "zeta"]);
    assert_eq!(provider.buckets[0].windows[0].reset_at, None);
    // Without a period there is nothing that could be compared later.
    assert!(!world.engine.view(world.now).measurement.can_start);
}
