/** One window: every battery as a moai that is as full as the battery is, standing on the same ground. */
import { About, Actions, Button, Choice, Hint, IconButton, Mark, Moai, Panel, Problem as Wrong, Switch } from "@noah/ui";
import { BatteryMedium, Bluetooth, Gamepad2, Headphones, Keyboard, Laptop, Mouse, Settings2, Smartphone, Zap, type LucideIcon } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api, onChanged, onSelfUpdate, type Device, type Kind, type Overview, type Problem, type SelfUpdate, type Settings } from "./api";
import { translator, type T } from "./i18n";
import { inTray, mood, nameOf, state, toggled, when } from "./words";
import licence from "../LICENSE?raw";

const parts = () => import("../THIRD_PARTY_NOTICES.txt?raw").then((file) => file.default);

export const ICON: Record<Kind, LucideIcon> = { laptop: Laptop, phone: Smartphone, mouse: Mouse, keyboard: Keyboard, headset: Headphones, gamepad: Gamepad2, other: BatteryMedium };
const TONE = { low: "cut", charging: "live", plain: "stone" } as const;
const LEVELS = [["0", "never"], ["10", "10%"], ["20", "20%"], ["30", "30%"]] as const;

function Here({ device, low, t }: { device: Device; low: number; t: T }) {
  const Picture = ICON[device.kind];
  const name = nameOf(device, t);
  const feels = mood(device, low);
  return (
    <li data-mood={feels}>
      <span role="meter" aria-label={name} aria-valuenow={device.level} aria-valuemin={0} aria-valuemax={100}>
        <Moai of="noah" size={140} filled={device.level} tone={TONE[feels]} />
      </span>
      <span className="ground" />
      <strong>{device.charging && <Zap size={19} aria-hidden="true" />}{device.rough ? t("rough", { level: device.level }) : `${device.level}%`}</strong>
      <h2><Picture size={17} strokeWidth={1.9} aria-hidden="true" />{name}</h2>
      <p>{state(device, low, t)}</p>
      {device.health !== null && <p>{t("health", { health: device.health })}</p>}
    </li>
  );
}

function selfText(self: SelfUpdate, t: T): string {
  if (self.step === "failed") return t(`self.${self.reason}`);
  if (self.step === "downloading") return t("self.downloading", { percent: self.percent });
  if (self.step === "available" || self.step === "ready") return "";
  return t(`self.${self.step}`);
}

/** Which batteries the icon beside the clock is about. */
function InTray({ overview, t, pick }: { overview: Overview; t: T; pick: (tray: string[]) => void }) {
  const { tray } = overview.settings;
  const devices = overview.devices ?? [];
  const shown = inTray(devices, tray).length;
  return (
    <fieldset className="picks">
      <legend>{t("tray")}</legend>
      <Button aria-pressed={tray.length === 0} onClick={() => pick([])}>{t("trayAll")}</Button>
      {devices.map((device) => {
        const Picture = ICON[device.kind];
        return <Button key={device.id} icon={Picture} aria-pressed={tray.includes(device.id)} onClick={() => pick(toggled(tray, device.id))}>{nameOf(device, t)}</Button>;
      })}
      {tray.length > 0 && shown !== 1 && <Hint>{t(shown === 0 ? "trayAway" : "trayMany")}</Hint>}
    </fieldset>
  );
}

function Options({ overview, self, t, keep, close }: { overview: Overview; self: SelfUpdate; t: T; keep: (work: Promise<void>) => void; close: () => void }) {
  const { settings } = overview;
  const change = (part: Partial<Settings>) => keep(api.saveSettings({ ...settings, ...part }));
  return (
    <Panel title={t("settings")} close={{ name: t("closeSettings"), run: close }}>
      <Choice label={t("warnAt")} value={String(settings.low)} options={LEVELS.map(([value, text]) => [value, text === "never" ? t(text) : text] as const)} onPick={(low) => change({ low: Number(low) })} />
      <InTray overview={overview} t={t} pick={(tray) => change({ tray })} />
      <Switch label={t("fullNotice")} on={settings.full} onChange={(full) => change({ full })} />
      <Switch label={t("keepRunning")} on={settings.keepRunning} onChange={(keepRunning) => change({ keepRunning })} />
      <Switch label={t("startWithWindows")} on={overview.startWithWindows} onChange={(on) => keep(api.setStartWithWindows(on))} />
      <Switch label={t("autoUpdate")} on={settings.autoUpdate} onChange={(autoUpdate) => change({ autoUpdate })} />
      <Choice label={t("language")} value={settings.language} options={[["th", "ไทย"], ["en", "English"]]} onPick={(language) => change({ language })} />
      <div className="version">
        <Hint role="status">{t("version", { version: overview.version })} {selfText(self, t)}</Hint>
        <Button disabled={self.step === "checking" || self.step === "downloading"} onClick={() => void api.checkUpdate()}>{t("check")}</Button>
      </div>
      <About of="battery" name="Battery" language={settings.language} licence={licence} parts={parts} />
    </Panel>
  );
}

export function App() {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [self, setSelf] = useState<SelfUpdate>({ step: "idle" });
  const [problem, setProblem] = useState<Problem | null>(null);
  const [options, setOptions] = useState(false);
  const load = useCallback(() => { void api.overview().then(setOverview); }, []);
  const keep = useCallback((work: Promise<void>) => {
    void work.then(() => setProblem(null), (error: Problem) => setProblem(error)).finally(load);
  }, [load]);

  useEffect(() => {
    load();
    void api.selfUpdate().then(setSelf);
    const stops = [onChanged(load), onSelfUpdate(setSelf)];
    const look = () => void api.look();
    const down = (event: KeyboardEvent) => { if (event.key === "Escape") setOptions(false); };
    window.addEventListener("focus", look);
    window.addEventListener("keydown", down);
    return () => {
      window.removeEventListener("focus", look);
      window.removeEventListener("keydown", down);
      for (const stop of stops) void stop.then((off) => off());
    };
  }, [load]);
  const language = overview?.settings.language ?? "th";
  useEffect(() => { document.documentElement.lang = language; }, [language]);

  if (!overview?.devices) return null;
  const t = translator(language);
  const { low } = overview.settings;
  const here = overview.devices.filter((device) => !device.away);
  const away = overview.devices.filter((device) => device.away);

  return (
    <>
      <div className="top">
        <Mark of="battery" size={40} />
        <h1>{t("here")}</h1>
        {(self.step === "available" || self.step === "ready") && <Actions><Button kind="primary" onClick={() => void api.installUpdate()}>{t("update", { version: self.version })}</Button></Actions>}
        <IconButton icon={Settings2} name={t("settings")} aria-pressed={options} onClick={() => setOptions(!options)} />
      </div>
      <main>
        {problem && <Wrong close={{ name: t("dismiss"), run: () => setProblem(null) }}>{t(problem)}</Wrong>}
        {options ? <Options overview={overview} self={self} t={t} keep={keep} close={() => setOptions(false)} /> : <>
        {here.length > 0 ? <ul className="here">{here.map((device) => <Here key={device.id} device={device} low={low} t={t} />)}</ul> : <div className="none"><Moai of="noah" size={120} state="ghost" /><h2>{t("none")}</h2><p>{t("noneHint")}</p><Button kind="primary" icon={Bluetooth} onClick={() => void api.bluetooth()}>{t("bluetoothSettings")}</Button></div>}
        {here.length === 1 && away.length === 0 && <Hint>{t("only")}</Hint>}
        {here.some((device) => device.rough && device.kind === "phone") && <Hint>{t("roughHint")}</Hint>}
        {away.length > 0 && (
          <section aria-labelledby="away">
            <h2 id="away">{t("away")}</h2>
            <ul className="away">
              {away.map((device) => {
                const Picture = ICON[device.kind];
                return (
                  <li key={device.id}>
                    <Picture size={20} strokeWidth={1.7} aria-hidden="true" />
                    <h3>{nameOf(device, t)}</h3>
                    <span>{device.told !== null && t("told", { time: when(device.told, new Date(), language) })}</span>
                    <strong>{device.level}%</strong>
                  </li>
                );
              })}
            </ul>
          </section>
        )}
        </>}
      </main>
    </>
  );
}
