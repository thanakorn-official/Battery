/** The card beside the tray: the number of its icon, and how much each device has. */
import { Card } from "@noah/ui";
import { Zap } from "@noah/ui/signs";
import { battery } from "@noah/ui/statues/battery";
import { useCallback, useEffect, useState } from "react";
import { api, onChanged, type Overview } from "./api";
import { Filled, ICON } from "./App";
import { translator } from "./i18n";
import { average, inTray, mood, nameOf, state } from "./words";

export function TrayCard() {
  const [overview, setOverview] = useState<Overview | null>(null);
  const load = useCallback(() => { void api.overview().then(setOverview); }, []);
  useEffect(() => {
    load();
    const stop = onChanged(load);
    window.addEventListener("focus", load);
    return () => { window.removeEventListener("focus", load); void stop.then((off) => off()); };
  }, [load]);
  if (!overview?.devices) return null;
  const { language, low, tray } = overview.settings;
  document.documentElement.lang = language;
  const t = translator(language);
  const here = overview.devices.filter((device) => !device.away);
  const chosen = inTray(here, tray);
  const level = average(chosen.length > 0 ? chosen : here);
  const [one] = chosen;
  const title = level === null ? t("none") : one && chosen.length === 1 ? here.length > 1 ? t("of", { name: nameOf(one, t), level }) : `${level}%` : t("average", { level });
  return (
    <Card of={battery} {...(level === null ? {} : { picture: <Filled level={level} mood={level <= low ? "low" : "plain"} /> })} title={title} text={level === null ? t("noneHint") : t("devices", { count: here.length })} onFit={api.fitCard} onClose={api.closeCard}>
      {here.length > 0 && (
        <ul className="ui-rows">
          {here.map((device) => {
            const Picture = ICON[device.kind];
            return (
              <li key={device.id} data-mood={mood(device, low)}>
                <Picture size={20} aria-hidden="true" />
                <span>{nameOf(device, t)}<small>{state(device, low, t)}</small></span>
                <i className="level" aria-hidden="true"><i style={{ width: `${device.level}%` }} /></i>
                <b>{device.charging && <Zap size={14} aria-hidden="true" />}{device.level}%</b>
              </li>
            );
          })}
        </ul>
      )}
    </Card>
  );
}
