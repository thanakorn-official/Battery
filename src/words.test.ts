import { expect, test } from "vitest";
import type { Device } from "./api";
import { translator } from "./i18n";
import { average, inTray, mood, nameOf, state, toggled, when } from "./words";

const t = translator("en");
const device = (part: Partial<Device>): Device => ({
  id: "a", name: "Mouse", kind: "mouse", link: "bluetooth", level: 50, rough: false, charging: false, away: false, told: null, minutes: null, health: null, ...part,
});

test("a device says the most useful thing about itself", () => {
  const say = (part: Partial<Device>) => state(device(part), 20, t);
  expect(say({})).toBe("Bluetooth");
  expect(say({ level: 20 })).toBe("Running low");
  expect(say({ level: 20, charging: true })).toBe("Charging");
  expect(say({ level: 100, charging: true })).toBe("Full");
  expect(say({ link: "own", minutes: 135 })).toBe("2 h 15 min left");
  expect(say({ link: "own", minutes: 9, level: 5 })).toBe("9 min left");
});

test("only what is here and not charging can be low", () => {
  expect(mood(device({ level: 5 }), 20)).toBe("low");
  expect(mood(device({ level: 5, away: true }), 20)).toBe("plain");
  expect(mood(device({ level: 5, charging: true }), 20)).toBe("charging");
  expect(mood(device({ level: 0 }), 0)).toBe("low");
});

test("this PC is named by the window", () => {
  expect(nameOf(device({ name: "" }), t)).toBe("This PC");
});

test("a time says its day once that day is over", () => {
  const now = new Date(2026, 11, 25, 12, 0);
  const at = (...parts: [number, number, number, number, number]) => when(new Date(...parts).getTime(), now, "en").replace(/ /g, " ");
  expect(at(2026, 11, 25, 4, 25)).toBe("04:25 AM");
  expect(at(2026, 9, 25, 4, 25)).toBe("Oct 25 04:25 AM");
  expect(at(2025, 9, 25, 4, 25)).toBe("Oct 25, 2025 04:25 AM");
});

test("the icon is about everything here until something is chosen", () => {
  const all = [device({ id: "a", level: 40 }), device({ id: "b", level: 80 }), device({ id: "c", away: true })];
  const level = (of: string[]) => average(inTray(all, of));
  expect(level([])).toBe(60);
  expect(level(["b"])).toBe(80);
  expect(level(["c"])).toBeNull();
  expect(toggled([], "a")).toEqual(["a"]);
  expect(toggled(["a", "b"], "a")).toEqual(["b"]);
  expect(toggled(["b"], "b")).toEqual([]);
});
