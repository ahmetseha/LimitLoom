import { FakeGateway } from "@/test/fakeGateway";
import { scenarios } from "@/test/fixtures";
import { StateStore } from "./stateStore";

test("an event during startup wins over the older initial answer", async () => {
  const gateway = new FakeGateway(scenarios.ready);
  const initial = gateway.state;
  gateway.getState = async () => {
    gateway.publish({ storage: "damaged" });
    return initial;
  };
  const store = await StateStore.connect(gateway);
  expect(store.get().storage).toBe("damaged");
});

test("late revisions are ignored and closing removes the subscription", async () => {
  const gateway = new FakeGateway(scenarios.ready);
  const store = await StateStore.connect(gateway);
  const listener = vi.fn();
  store.subscribe(listener);
  gateway.publish({});
  const newest = store.get();
  for (const accept of gateway.stateListeners) accept({ ...scenarios.critical, revision: 1 });
  expect(store.get()).toBe(newest);
  expect(listener).toHaveBeenCalledTimes(1);
  store.close();
  expect(gateway.stateListeners.size).toBe(0);
});

test("a different contract version stops the start", async () => {
  const gateway = new FakeGateway({ ...scenarios.ready, contractVersion: 999 });
  await expect(StateStore.connect(gateway)).rejects.toThrow("different versions");
  expect(gateway.stateListeners.size).toBe(0);
});
