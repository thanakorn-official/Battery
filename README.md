# Battery

ดูแบตของคอมและทุกอย่างที่เชื่อมต่ออยู่ในหน้าต่างเดียว แล้วเตือนก่อนหมด เป็น Toolkit ของ [NOAH](https://github.com/thanakorn-official/NOAH) และใช้เดี่ยว ๆ ได้

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/window-dark.png">
  <img src="docs/window-light.png" alt="หน้าต่าง Battery: หัวข้อบอกให้ชาร์จคีย์บอร์ดก่อน คอม 78% เมาส์ 82% คีย์บอร์ด 14% สีแดง และมือถือที่กำลังชาร์จ 64%" width="720">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/card-dark.png">
  <img src="docs/card-light.png" alt="การ์ดข้างนาฬิกา: แบตเฉลี่ย และแบตของทุกเครื่อง" width="340">
</picture>

- **ชาร์จอะไรก่อน**: บรรทัดบนสุดบอกเครื่องที่ใกล้หมดที่สุด หรือบอกว่าแบตพอทุกเครื่อง
- **คอมเครื่องนี้**: เวลาที่ใช้ได้อีกและสุขภาพแบต ถ้าผู้ผลิตใส่ข้อมูลมาให้
- **บลูทูธ**: เมาส์ คีย์บอร์ด หูฟัง และจอยที่บอกแบตกับ Windows เครื่องที่ไม่ได้ต่ออยู่จะแสดงค่าล่าสุดพร้อมเวลา
- **เมาส์และคีย์บอร์ดไร้สายที่ใช้ตัวรับ 2.4G** แบบ Rongyuan ซึ่งหลายยี่ห้อใช้ เช่น Attack Shark, AJAZZ, Akko และ MonsGeek
- **มือถือและแท็บเล็ตที่เสียบสาย USB**: ไม่ต้องลงแอปในมือถือ
- เตือนเมื่อเหลือ 10, 20 หรือ 30% และบอกเมื่อชาร์จเต็มถ้าต้องการ
- ไอคอนข้างนาฬิกาบอกเปอร์เซ็นต์ เลือกได้ว่าจะแสดงแบตของเครื่องไหน หรือค่าเฉลี่ยของทุกเครื่อง คลิกเพื่อดูการ์ด คลิกขวาเพื่อเปิดหน้าต่างหรือออก
- ส่งแบตของทุกเครื่องให้ [Deck](https://github.com/thanakorn-official/Deck) แสดงบนมือถือได้
- ภาษาไทยและอังกฤษ ธีมสว่างและมืดตาม Windows อัปเดตตัวเองได้

## ทำไมบางเครื่องไม่ขึ้น หรือตัวเลขไม่ตรง

- เมาส์และคีย์บอร์ดไร้สายที่ใช้ตัวรับ USB แบบอื่น ไม่บอกแบตกับ Windows ต้องดูในโปรแกรมของยี่ห้อนั้น
- เมาส์ที่ใช้ตัวรับ 2.4G จะอยู่ใน "ไม่ได้เชื่อมต่อ" ตอนที่หลับ ขยับแล้วจะกลับมา ตอนเสียบสายชาร์จจะไม่บอกเปอร์เซ็นต์ใหม่จนกว่าจะถอดสาย
- หูฟังบางรุ่นบอกแบตเฉพาะกับมือถือ
- มือถือบางรุ่นบอกคอมแค่ตอนเสียบสาย โปรแกรมจะเขียนว่า "ประมาณ" ถ้าเปิด USB debugging และมี adb ในเครื่อง (มาพร้อม [Cast](https://github.com/thanakorn-official/Cast)) จะได้เลขเดียวกับหน้าจอมือถือ

## ติดตั้ง

ติดตั้งผ่าน NOAH หรือโหลด `Battery_<เวอร์ชัน>_x64-setup.exe` จาก[หน้า Releases](https://github.com/thanakorn-official/Battery/releases/latest) ไม่ต้องใช้สิทธิ์ผู้ดูแล

## พัฒนา

ต้องมี Node.js 24, Rust 1.92 ขึ้นไป (MSVC) และ WebView2

```powershell
corepack enable
pnpm install
pnpm tauri dev
```

ตรวจงาน: `pnpm typecheck`, `pnpm test` และ `cargo test` ใน `src-tauri`

```text
src/                        หน้าต่าง (React)
src-tauri/src/laptop.rs     แบตของคอม
src-tauri/src/bluetooth.rs  แบตที่อุปกรณ์บลูทูธบอก Windows ไว้
src-tauri/src/dongle.rs     เมาส์และคีย์บอร์ดบนตัวรับ 2.4G
src-tauri/src/portable.rs   มือถือที่เสียบสาย ผ่านช่องทางโอนไฟล์
src-tauri/src/adb.rs        มือถือที่เปิด USB debugging
src-tauri/src/tray.rs       ไอคอนข้างนาฬิกา
src-tauri/src/notice.rs     เตือนเมื่อไร และไม่เตือนซ้ำเมื่อไร
```

ปล่อยเวอร์ชันใหม่ตาม[วิธีของ NOAH](https://github.com/thanakorn-official/NOAH/blob/main/docs/RELEASING.md)

## ผู้สร้าง

© 2026 Thanakorn Ruenayu ([@thanakorn-official](https://github.com/thanakorn-official)) โค้ดใช้สัญญาอนุญาต [MIT](LICENSE) ซึ่งให้นำไปใช้ต่อได้ แต่ต้องคงชื่อผู้สร้างไว้

วิธีถามแบตจากตัวรับ 2.4G และรายชื่อตัวรับ มาจาก [BatteryTray](https://github.com/qu1ncky/BatteryTray) (MIT, © 2026 qu1ncky)
