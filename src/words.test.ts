import { expect, test } from "vitest";
import type { Device } from "./api";
import { translator } from "./i18n";
import { average, inTray, mood, nameOf, state, summary, toggled, when } from "./words";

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

test("a time says its day once that day is over, in 24 hours", () => {
  const now = new Date(2026, 11, 25, 12, 0);
  const at = (...parts: [number, number, number, number, number]) => when(new Date(...parts).getTime(), now, "en");
  expect(at(2026, 11, 25, 16, 25)).toBe("16:25");
  expect(at(2026, 9, 25, 4, 25)).toBe("25 Oct 04:25");
  expect(at(2025, 9, 25, 4, 25)).toBe("25 Oct 2025 04:25");
  expect(when(new Date(2025, 9, 25, 4, 25).getTime(), now, "th")).toBe("25 ต.ค. 2568 04:25");
});

test("the window opens with what to charge next, the emptiest first", () => {
  const say = (...all: Partial<Device>[]) => summary(all.map(device), 20, t);
  expect(say({ level: 80 })).toEqual({ title: "Every battery is fine", lead: "80% left" });
  expect(say({ level: 80 }, { level: 60 }).lead).toBe("70% on average, 2 devices");
  expect(say({ level: 80 }, { name: "Keyboard", level: 14 })).toEqual({ title: "Charge Keyboard next", lead: "14% left" });
  expect(say({ level: 18 }, { name: "Keyboard", level: 9 })).toEqual({ title: "2 devices need charging", lead: "Keyboard 9%, Mouse 18%" });
  expect(say({ level: 5, charging: true }).title).toBe("Every battery is fine");
  expect(say()).toEqual({ title: "No battery found yet" });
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
