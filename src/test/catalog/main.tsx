// Development server only: catalog.html shows the production components in all states.
import "@/design/tokens/index.css";
import { createRoot } from "react-dom/client";
import { Button } from "@/design/atoms/Button";
import { IconButton } from "@/design/atoms/IconButton";
import { LabeledSwitch, SegmentedField, SelectField, TextInputField } from "@/design/molecules/fields";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { LimitFigure } from "@/design/molecules/LimitFigure";
import { LimitRow, type LimitRowProps } from "@/design/molecules/LimitRow";
import { ConnectionRow, ConnectionTable } from "@/design/organisms/ConnectionRow";

const ignore = () => undefined;

const rows: Record<string, LimitRowProps> = {
  Normal: { label: "5 hours", valueText: "76% left", value: { kind: "current", percent: 76, tone: "normal", moment: 45 }, segments: 5, detail: "Resets in 2 hr 14 min" },
  "Full, 100 %": { label: "5 hours", valueText: "100% left", value: { kind: "current", percent: 100, tone: "normal" }, detail: "Resets in 5 hr" },
  "Exhausted, 0 %": { label: "5 hours", valueText: "0% left", value: { kind: "current", percent: 0, tone: "critical" }, status: "Used up", detail: "Resets in 12 min" },
  Low: { label: "7 days", valueText: "12% left", value: { kind: "current", percent: 12, tone: "low" }, status: "Low", detail: "Resets in 5 days" },
  Critical: { label: "7 days", valueText: "4% left", value: { kind: "current", percent: 4, tone: "critical" }, status: "Critical", detail: "Resets in 1 day" },
  Measuring: { label: "5 hours", valueText: "69% left", value: { kind: "current", percent: 69, tone: "normal", mark: 76 }, detail: "Resets in 2 hr", notes: ["7 percentage points used"] },
  Stale: { label: "5 hours", valueText: "12% left", value: { kind: "stale" }, status: "Stale data", detail: "Last reading: 18 min. ago. The current value is unknown." },
  "Waiting for reset": { label: "5 hours", valueText: "—", value: { kind: "none" }, status: "Waiting for new data", detail: "The reset time has passed." },
  "Long name": { label: "Außergewöhnlich langer Name eines Limitzeitraums mit vielen Wörtern", valueText: "less than 0.1% left", value: { kind: "current", percent: 0.04, tone: "critical" }, status: "Critical", detail: "Zurücksetzung in 2 Tagen 23 Std." },
};

function Components() {
  return (
    <div className="grid gap-6">
      {Object.entries(rows).map(([name, row]) => (
        <section key={name} className="grid gap-2">
          <h3 className="m-0 text-small text-muted">{name}</h3>
          <LimitRow {...row} />
        </section>
      ))}
      <div className="grid grid-cols-2 gap-6">
        <LimitFigure {...rows.Normal!} figure="76%" timer="2 hr 14 min" />
        <LimitFigure {...rows.Low!} segments={7} figure="12%" timer="5 days" />
        <LimitFigure {...rows.Stale!} figure="12%" />
        <LimitFigure {...rows["Waiting for reset"]!} figure="—" />
      </div>
      <ConnectionTable>
        {(["on", "off", "busy", "attention"] as const).map((tone) => (
          <ConnectionRow
            key={tone}
            name="Tool"
            tone={tone}
            state={`State ${tone}`}
            text="What it is, or what to do next."
            actions={<Button variant="primary" onPress={ignore}>Next step</Button>}
            moreLabel="More"
            more={<p>Explanation</p>}
          />
        ))}
      </ConnectionTable>
      <div className="flex flex-wrap items-center gap-2">
        <Button variant="primary" onPress={ignore}>Primary</Button>
        <Button onPress={ignore}>Secondary</Button>
        <Button variant="danger" onPress={ignore}>Danger</Button>
        <Button variant="quiet" onPress={ignore}>Quiet</Button>
        <Button disabled onPress={ignore}>Disabled</Button>
        <IconButton icon="refresh" label="Refresh" onPress={ignore} />
        <IconButton icon="refresh" label="Refreshing" busy onPress={ignore} />
        <IconButton icon="settings" label="Not available" disabled onPress={ignore} />
      </div>
      <InlineNotice action={<Button onPress={ignore}>Try again</Button>}>Codex is signed out. Sign in there and try again.</InlineNotice>
      <LabeledSwitch label="Switch, on" hint="With an explanation" value onChange={ignore} />
      <LabeledSwitch label="Switch, off" value={false} onChange={ignore} />
      <LabeledSwitch label="Switch, disabled" value disabled onChange={ignore} />
      <SegmentedField label="Segments" value="b" onChange={ignore} options={["a", "b", "c"].map((value) => ({ value, label: `Option ${value}` }))} />
      <SelectField label="Select" value="a" onChange={ignore} options={[{ value: "a", label: "Same as Windows" }]} />
      <TextInputField label="Number, invalid" type="number" value="120" invalid onChange={ignore} onCommit={ignore} />
    </div>
  );
}

document.body.style.overflow = "auto";
createRoot(document.getElementById("root")!).render(
  <div className="flex">
    {["black", "light"].map((theme) => (
      <main key={theme} data-theme={theme} className="w-96 bg-surface p-4 text-ink">
        <h2 className="mt-0 text-page font-semibold">{theme}</h2>
        <Components />
      </main>
    ))}
  </div>,
);
