import type { Language } from "./api";

const th = {
  average: "เฉลี่ย {level}%", of: "{name} {level}%", devices: "เชื่อมต่ออยู่ {count} เครื่อง",
  enough: "แบตพอทุกเครื่อง", averageOf: "เฉลี่ย {level}% จาก {count} เครื่อง", levelNow: "เหลือ {level}%",
  due: "ชาร์จ {name} ก่อน", dueLeft: "เหลือ {level}%", dueMany: "ควรชาร์จ {count} เครื่อง",
  away: "ไม่ได้เชื่อมต่อ", thisPc: "คอมเครื่องนี้",
  none: "ยังไม่พบแบตเตอรี่", noneHint: "เชื่อมต่อเมาส์หรือหูฟังบลูทูธ เสียบตัวรับ 2.4G ที่รองรับ หรือเสียบมือถือด้วยสาย USB แล้วจะเห็นที่นี่",
  only: "ต่ออุปกรณ์บลูทูธหรือเสียบมือถือด้วยสาย USB แล้วจะเห็นแบตของเครื่องนั้นที่นี่",
  charging: "กำลังชาร์จ", full: "เต็มแล้ว", low: "ใกล้หมด", bluetooth: "บลูทูธ", cable: "สาย USB", dongle: "ตัวรับ 2.4G", own: "ใช้แบตอยู่",
  rough: "ประมาณ {level}%", roughHint: "มือถือบางรุ่นบอกคอมแค่ตอนเสียบสาย ถ้าอยากได้เลขเดียวกับหน้าจอมือถือ ให้เปิด USB debugging",
  left: "ใช้ได้อีก {time}", hours: "{h} ชม. {m} นาที", minutes: "{m} นาที",
  health: "สุขภาพแบต {health}%", told: "บอกไว้เมื่อ {time}",
  bluetoothSettings: "เปิดตั้งค่าบลูทูธ",
  settings: "ตั้งค่า", warnings: "การเตือน", warnAt: "เตือนเมื่อแบตเหลือ", never: "ไม่เตือน",
  dismiss: "ปิดคำเตือนนี้",
  tray: "ไอคอนข้างนาฬิกาแสดงแบตของ", trayAll: "ทุกเครื่องที่ต่ออยู่ (เฉลี่ย)",
  trayMany: "เลือกไว้หลายเครื่อง ไอคอนแสดงค่าเฉลี่ย", trayAway: "เครื่องที่เลือกไม่ได้ต่ออยู่ ไอคอนจะแสดงเลขเมื่อต่ออีกครั้ง",
  fullNotice: "บอกเมื่อคอมหรือมือถือชาร์จเต็ม",
  keepRunning: "ปิดหน้าต่างแล้วยังเตือนอยู่", keepHint: "Battery อยู่ในแถบไอคอนข้างนาฬิกา",
  disk: "บันทึกไม่ได้ เช็กพื้นที่ว่างในเครื่อง",
  update: "อัปเดตเป็น {version}",
} as const;
export type Key = keyof typeof th;
const en: Record<Key, string> = {
  average: "{level}% on average", of: "{name} {level}%", devices: "Connected: {count}",
  enough: "Every battery is fine", averageOf: "{level}% on average, {count} devices", levelNow: "{level}% left",
  due: "Charge {name} next", dueLeft: "{level}% left", dueMany: "{count} devices need charging",
  away: "Not connected", thisPc: "This PC",
  none: "No battery found yet", noneHint: "Connect a Bluetooth mouse or headset, plug in a supported 2.4G receiver, or plug in a phone with a USB cable, and it shows up here.",
  only: "Connect a Bluetooth device or plug in a phone with a USB cable to see its battery here.",
  charging: "Charging", full: "Full", low: "Running low", bluetooth: "Bluetooth", cable: "USB cable", dongle: "2.4G receiver", own: "On battery",
  rough: "About {level}%", roughHint: "Some phones tell the PC only when they are plugged in. Turn on USB debugging to get the number on the phone's own screen.",
  left: "{time} left", hours: "{h} h {m} min", minutes: "{m} min",
  health: "Battery health {health}%", told: "As of {time}",
  bluetoothSettings: "Open Bluetooth settings",
  settings: "Settings", warnings: "Warnings", warnAt: "Warn when a battery is at", never: "Never",
  dismiss: "Close this warning",
  tray: "The icon beside the clock shows", trayAll: "All that are connected (average)",
  trayMany: "Several are chosen, so the icon shows their average.", trayAway: "What you chose is not connected. The icon shows a number once it is back.",
  fullNotice: "Say when this PC or a phone is full",
  keepRunning: "Keep warning after the window is closed", keepHint: "Battery stays next to the clock.",
  disk: "Could not save. Check your free disk space.",
  update: "Update to {version}",
};
export type T = (key: Key, values?: Record<string, string | number>) => string;
export function translator(language: Language): T {
  const texts: Record<Key, string> = language === "th" ? th : en;
  return (key, values = {}) => texts[key].replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole));
}
