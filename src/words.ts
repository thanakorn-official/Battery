import { clock, day, moment } from "@noah/ui";
import type { Device, Language } from "./api";
import type { T } from "./i18n";

export type Mood = "low" | "charging" | "plain";

export function mood({ away, charging, level }: Device, low: number): Mood {
  if (away) return "plain";
  return charging ? "charging" : level <= low ? "low" : "plain";
}

/** What the icon beside the clock is about: everything that is here, unless some were chosen. As in tray.rs. */
export const inTray = (devices: readonly Device[], of: readonly string[]) =>
  devices.filter((device) => !device.away && (of.length === 0 || of.includes(device.id)));

/** Taking the last one out is all of them again. */
export const toggled = (of: readonly string[], id: string) =>
  of.includes(id) ? of.filter((other) => other !== id) : [...of, id];

/** What the tray shows too. */
export const average = (devices: readonly Device[]) =>
  devices.length === 0 ? null : Math.round(devices.reduce((sum, { level }) => sum + level, 0) / devices.length);

export const nameOf = (device: Device, t: T) => device.name || t("thisPc");

function lasts(minutes: number, t: T): string {
  const [h, m] = [Math.floor(minutes / 60), minutes % 60];
  return h > 0 ? t("hours", { h, m }) : t("minutes", { m });
}

/** What there is to say about a connected device below its level, the most useful first. */
export function state(device: Device, low: number, t: T): string {
  if (device.charging) return t(device.level === 100 ? "full" : "charging");
  if (device.minutes !== null) return t("left", { time: lasts(device.minutes, t) });
  if (mood(device, low) === "low") return t("low");
  return t(device.link);
}

/** What matters most now: the one to charge, or that nothing has to be. */
export function summary(here: readonly Device[], low: number, t: T): { title: string; lead?: string } {
  const due = here.filter((device) => mood(device, low) === "low").sort((a, b) => a.level - b.level);
  const [first] = due;
  if (first && due.length === 1) return { title: t("due", { name: nameOf(first, t) }), lead: t("dueLeft", { level: first.level }) };
  if (first) return { title: t("dueMany", { count: due.length }), lead: due.map((device) => `${nameOf(device, t)} ${device.level}%`).join(", ") };
  const level = average(here);
  if (level === null) return { title: t("none") };
  return { title: t("enough"), lead: here.length > 1 ? t("averageOf", { level, count: here.length }) : t("levelNow", { level }) };
}

/** Only the time if it was today, otherwise the day too, and the year if it was another one. */
export function when(told: number, now: Date, language: Language): string {
  const year = new Date(told).getFullYear();
  if (year === now.getFullYear()) return moment(told, now.getTime(), language);
  return `${day(told, language)} ${language === "th" ? year + 543 : year} ${clock(told, language)}`;
}
