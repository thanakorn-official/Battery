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

/** Only the time if it was today, otherwise the day too. */
export function when(told: number, now: Date, language: Language): string {
  const then = new Date(told);
  const time = then.toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" });
  if (then.toDateString() === now.toDateString()) return time;
  const day: Intl.DateTimeFormatOptions = { day: "numeric", month: "short" };
  if (then.getFullYear() !== now.getFullYear()) day.year = "numeric";
  return `${then.toLocaleDateString(language, day)} ${time}`;
}
