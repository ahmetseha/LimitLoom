import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";

afterEach(cleanup);

window.matchMedia ??= (query) =>
  Object.assign(new EventTarget(), { matches: query.includes("dark"), media: query, onchange: null, addListener: () => undefined, removeListener: () => undefined }) as unknown as MediaQueryList;

window.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
