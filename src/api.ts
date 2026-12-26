import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Kind = "laptop" | "phone" | "mouse" | "keyboard" | "headset" | "gamepad" | "other";
export interface Device {
  id: string;
  /** Empty for this PC. */
  name: string;
  kind: Kind;
  link: "own" | "bluetooth" | "cable" | "dongle";
  level: number;
  rough: boolean;
  charging: boolean;
  away: boolean;
  told: number | null;
  minutes: number | null;
  health: number | null;
}
export type Language = "th" | "en";
export interface Settings { low: number; full: boolean; keepRunning: boolean; autoUpdate: boolean; tray: string[]; language: Language }
export interface Overview { devices: Device[] | null; settings: Settings; startWithWindows: boolean; version: string }
export type Problem = "disk";
export type SelfUpdate =
  | { step: "idle" | "checking" | "upToDate" }
  | { step: "available" | "ready"; version: string; notes: string }
  | { step: "downloading"; version: string; percent: number }
  | { step: "failed"; reason: "offline" | "signature" | "install" };

export const api = {
  overview: () => invoke<Overview>("overview"),
  look: () => invoke<void>("look"),
  bluetooth: () => invoke<void>("bluetooth"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  setStartWithWindows: (on: boolean) => invoke<void>("set_start_with_windows", { on }),
  selfUpdate: () => invoke<SelfUpdate>("self_update_state"),
  checkUpdate: () => invoke<void>("self_update_check"),
  installUpdate: () => invoke<void>("self_update_install"),
  fitCard: (height: number, first: boolean) => invoke<void>("card_fit", { height, first }),
  closeCard: () => invoke<void>("card_close"),
};
export const onChanged = (run: () => void) => listen("battery://changed", run);
export const onSelfUpdate = (run: (state: SelfUpdate) => void) =>
  listen<SelfUpdate>("noah://self-update", (event) => run(event.payload));
