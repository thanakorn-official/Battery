# Battery

ดูแบตของคอมและทุกอย่างที่เชื่อมต่ออยู่ในหน้าต่างเดียว แล้วเตือนก่อนหมด เป็น Toolkit ของ [NOAH](https://github.com/thanakorn-official/NOAH) และใช้เดี่ยว ๆ ได้

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/window-dark.png">
  <img src="docs/window-light.png" alt="หน้าต่าง Battery: คอม 78% เมาส์ 12% สีแดง คีย์บอร์ด 55% และมือถือที่กำลังชาร์จ 64%" width="720">
</picture>

- **คอมเครื่องนี้**: เวลาที่ใช้ได้อีกและสุขภาพแบต ถ้าผู้ผลิตใส่ข้อมูลมาให้
- **บลูทูธ**: เมาส์ คีย์บอร์ด หูฟัง และจอยที่บอกแบตกับ Windows เครื่องที่ไม่ได้ต่ออยู่จะแสดงค่าล่าสุดพร้อมเวลา
- **มือถือและแท็บเล็ตที่เสียบสาย USB**: ไม่ต้องลงแอปในมือถือ
- เตือนเมื่อเหลือ 10, 20 หรือ 30% และบอกเมื่อชาร์จเต็มถ้าต้องการ
- ไอคอนข้างนาฬิกาเต็มเท่ากับเครื่องที่แบตเหลือน้อยที่สุด ชี้เพื่อดูทุกเครื่อง
- ภาษาไทยและอังกฤษ ธีมสว่างและมืดตาม Windows อัปเดตตัวเองได้

## ทำไมบางเครื่องไม่ขึ้น หรือตัวเลขไม่ตรง

- เมาส์และคีย์บอร์ดไร้สายที่ใช้ตัวรับ USB ของยี่ห้อเอง ส่วนใหญ่ไม่บอกแบตกับ Windows ต้องดูในโปรแกรมของยี่ห้อนั้น
- หูฟังบางรุ่นบอกแบตเฉพาะกับมือถือ
- มือถือบางรุ่นบอกคอมแค่ตอนเสียบสาย โปรแกรมจะเขียนว่า "ประมาณ" ถ้าเปิด USB debugging และมี adb ในเครื่อง (มาพร้อม [Cast](https://github.com/thanakorn-official/Cast)) จะได้เลขเดียวกับหน้าจอมือถือ

## ติดตั้ง

ติดตั้งผ่าน NOAH หรือโหลด `NOAH-Battery_<เวอร์ชัน>_x64-setup.exe` จาก[หน้า Releases](https://github.com/thanakorn-official/Battery/releases/latest) ไม่ต้องใช้สิทธิ์ผู้ดูแล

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
src-tauri/src/portable.rs   มือถือที่เสียบสาย ผ่านช่องทางโอนไฟล์
src-tauri/src/adb.rs        มือถือที่เปิด USB debugging
src-tauri/src/notice.rs     เตือนเมื่อไร และไม่เตือนซ้ำเมื่อไร
```

ปล่อยเวอร์ชันใหม่ตาม[วิธีของ NOAH](https://github.com/thanakorn-official/NOAH/blob/main/docs/RELEASING.md)
