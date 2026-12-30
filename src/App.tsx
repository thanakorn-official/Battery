/** One window: what to charge next, then every device as a moai that is as full as its battery. */
import { Box, Button, Choice, Empty, Frame, Hint, IconButton, Item, Moai, Page, Problem as Wrong, Section, Settings, Stand, Switch, Tile, type SelfUpdate } from "@noah/ui";
import { BatteryMedium, Bluetooth, Gamepad2, Headphones, Keyboard, Laptop, Mouse, Settings2, Smartphone, Zap, type LucideIcon } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api, onChanged, onSelfUpdate, type Device, type Kind, type Overview, type Problem, type Settings as Set } from "./api";
import { translator, type T } from "./i18n";
import { inTray, mood, nameOf, state, summary, toggled, when } from "./words";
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
    <li className="device" data-mood={feels}>
      <span role="meter" aria-label={name} aria-valuenow={device.level} aria-valuemin={0} aria-valuemax={100}>
        <Stand of="noah" size={124} filled={device.level} tone={TONE[feels]} />
      </span>
      <strong>{device.charging && <Zap size={20} aria-hidden="true" />}{device.rough ? t("rough", { level: device.level }) : `${device.level}%`}</strong>
      <h2><Picture size={17} strokeWidth={1.9} aria-hidden="true" />{name}</h2>
      <p>{state(device, low, t)}</p>
      {device.health !== null && <p>{t("health", { health: device.health })}</p>}
    </li>
  );
}

/** Which batteries the icon beside the clock is about. */
function InTray({ overview, t, pick }: { overview: Overview; t: T; pick: (tray: string[]) => void }) {
  const { tray } = overview.settings;
  const devices = overview.devices ?? [];
  const shown = inTray(devices, tray).length;
  return (
    <Section title={t("tray")} {...(tray.length > 0 && shown !== 1 ? { hint: t(shown === 0 ? "trayAway" : "trayMany") } : {})}>
      <div className="picks" role="group" aria-label={t("tray")}>
        <Button aria-pressed={tray.length === 0} onClick={() => pick([])}>{t("trayAll")}</Button>
        {devices.map((device) => <Button key={device.id} icon={ICON[device.kind]} aria-pressed={tray.includes(device.id)} onClick={() => pick(toggled(tray, device.id))}>{nameOf(device, t)}</Button>)}
      </div>
    </Section>
  );
}

function Devices({ devices, low, language, t }: { devices: readonly Device[]; low: number; language: Set["language"]; t: T }) {
  const here = devices.filter((device) => !device.away);
  const away = devices.filter((device) => device.away);
  const said = summary(here, low, t);
  return (
    <Page title={said.title} lead={said.lead}>
      {here.length > 0 ? <ul className="devices">{here.map((device) => <Here key={device.id} device={device} low={low} t={t} />)}</ul> : (
        <Empty picture={<Moai of="noah" size={112} state="ghost" />} text={t("noneHint")}><Button kind="primary" icon={Bluetooth} onClick={() => void api.bluetooth()}>{t("bluetoothSettings")}</Button></Empty>
      )}
      {here.length === 1 && away.length === 0 && <Hint>{t("only")}</Hint>}
      {here.some((device) => device.rough && device.kind === "phone") && <Hint>{t("roughHint")}</Hint>}
      {away.length > 0 && (
        <Section title={t("away")}>
          <Box label={t("away")}>
            {away.map((device) => <Item key={device.id} picture={<Tile icon={ICON[device.kind]} off />} title={nameOf(device, t)} text={device.told !== null && t("told", { time: when(device.told, new Date(), language) })} end={<strong className="level-then">{device.level}%</strong>} />)}
          </Box>
        </Section>
      )}
    </Page>
  );
}

export function App() {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [self, setSelf] = useState<SelfUpdate>({ step: "idle" });
  const [problem, setProblem] = useState<Problem | null>(null);
  const [setting, setSetting] = useState(false);
  const load = useCallback(() => { void api.overview().then(setOverview); }, []);
  const keep = useCallback((work: Promise<void>) => {
    void work.then(() => setProblem(null), (error: Problem) => setProblem(error)).finally(load);
  }, [load]);

  useEffect(() => {
    load();
    void api.selfUpdate().then(setSelf);
    const stops = [onChanged(load), onSelfUpdate(setSelf)];
    const look = () => void api.look();
    window.addEventListener("focus", look);
    return () => { window.removeEventListener("focus", look); for (const stop of stops) void stop.then((off) => off()); };
  }, [load]);
  const language = overview?.settings.language ?? "th";
  useEffect(() => { document.documentElement.lang = language; }, [language]);

  if (!overview?.devices) return null;
  const t = translator(language);
  const { settings } = overview;
  const change = (part: Partial<Set>) => keep(api.saveSettings({ ...settings, ...part }));

  return (
    <Frame of="battery" name="Battery" at={setting ? "settings" : "devices"} top={<>
      {(self.step === "available" || self.step === "ready") && <Button kind="primary" onClick={() => void api.installUpdate()}>{t("update", { version: self.version })}</Button>}
      <IconButton icon={Settings2} name={t("settings")} aria-pressed={setting} onClick={() => setSetting(!setting)} />
    </>}>
      {problem && <Wrong close={{ name: t("dismiss"), run: () => setProblem(null) }}>{t(problem)}</Wrong>}
      {setting ? (
        <Settings of="battery" name="Battery" version={overview.version} language={language} onLanguage={(language) => change({ language })}
          start={{ on: overview.startWithWindows, onChange: (on) => keep(api.setStartWithWindows(on)) }}
          work={<Switch label={t("keepRunning")} hint={t("keepHint")} on={settings.keepRunning} onChange={(keepRunning) => change({ keepRunning })} />}
          update={self} auto={settings.autoUpdate} onAuto={(autoUpdate) => change({ autoUpdate })} onCheck={() => void api.checkUpdate()} onInstall={() => void api.installUpdate()}
          licence={licence} parts={parts} onClose={() => setSetting(false)}>
          <Section title={t("warnings")}>
            <Box plain>
              <Choice row label={t("warnAt")} value={String(settings.low)} options={LEVELS.map(([value, text]) => [value, text === "never" ? t(text) : text] as const)} onPick={(low) => change({ low: Number(low) })} />
              <Switch label={t("fullNotice")} on={settings.full} onChange={(full) => change({ full })} />
            </Box>
          </Section>
          <InTray overview={overview} t={t} pick={(tray) => change({ tray })} />
        </Settings>
      ) : <Devices devices={overview.devices} low={settings.low} language={language} t={t} />}
    </Frame>
  );
}
