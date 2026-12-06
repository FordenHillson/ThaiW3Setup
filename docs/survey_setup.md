# คู่มือตั้งค่าแบบสอบถาม Supabase (ทำครั้งเดียว ~2 นาที)

ระบบแบบสอบถามของ `ThaiW3Setup` ใช้ **Supabase (PostgreSQL + RLS + RPC)** เพื่อให้:
- **1 เครื่อง = 1 เสียง** (ใช้ SHA-256 hash จาก Machine ID ของเครื่อง ไม่ส่งข้อมูลระบุตัวตน)
- **เปลี่ยนคำตอบได้ตลอดเวลา** ตราบใดที่ยังเปิดรับความคิดเห็น
- **กันสแปมฝั่งเซิร์ฟเวอร์** (จำกัด burst และจำนวนเครื่องใหม่ต่อ IP โดยไม่กระทบเน็ต CGNAT)
- **เปิด/ปิดแบบสอบถามจากระยะไกลได้** โดยไม่ต้องออกอัปเดตตัวโปรแกรมใหม่

---

## ขั้นตอนที่ 1: สร้างโปรเจกต์ Supabase

1. ไปที่ [Supabase Dashboard](https://supabase.com/dashboard) แล้วกด **New project**
2. ตั้งชื่อโปรเจกต์ (เช่น `thaiw3setup-survey`) เลือก Region เป็น **Singapore (`ap-southeast-1`)** และตั้งรหัสผ่านฐานข้อมูล

## ขั้นตอนที่ 2: รันสคริปต์สร้างตารางและฟังก์ชัน

1. ในโปรเจกต์ที่สร้าง เปิดเมนู **SQL Editor** ด้านซ้าย → กด **New query**
2. คัดลอกเนื้อหาทั้งหมดจากไฟล์ [supabase_survey.sql](supabase_survey.sql) ไปวางแล้วกด **Run**
3. ตรวจสอบในเมนู **Table Editor** ว่ามีตาราง `surveys` (มีแถว `dlc-songs-of-the-past` ที่ `is_open = true`), `survey_votes` และ `survey_rate_events` เรียบร้อยแล้ว

## ขั้นตอนที่ 3: นำ URL และ Publishable (Anon) Key มาใส่ในแอป

1. ไปที่ **Project Settings → Data API** (หรือ **API**) เพื่อคัดลอก:
   - **Project URL** (เช่น `https://xxxxxxxxxxxx.supabase.co`)
   - **Publishable / anon key** (ไม่ใช่ `service_role` หรือ secret key)
2. ใส่ค่าทั้งสองลงในไฟล์ `crates/thaiw3-core/src/survey.rs`:
   - `DEFAULT_SUPABASE_URL`
   - `DEFAULT_SUPABASE_ANON_KEY`
   *(หรือกำหนดเป็น Environment Variable `THAIW3_SURVEY_SUPABASE_URL` และ `THAIW3_SURVEY_SUPABASE_ANON_KEY` ตอน build release / ทดสอบก็ได้)*

> **หมายเหตุความปลอดภัย:** คีย์ `anon` / Publishable ปลอดภัยที่จะฝังในแอปเดสก์ท็อป เพราะทุกตารางเปิด RLS และปิดสิทธิ์อ่าน/เขียนตรงทั้งหมด แอปเรียกได้เฉพาะ 2 RPC (`get_survey_state` และ `submit_survey_vote`) เท่านั้น

## ขั้นตอนที่ 4: การดูคะแนนจริง และ การปิดรับโหวตในอนาคต

- **ดูคะแนนสรุป:** เปิด **SQL Editor** แล้วรัน:
  ```sql
  select * from public.survey_summary;
  ```
  หรือดูตารางดิบ `survey_votes` ใน **Table Editor** เพื่อเช็คแยกตาม `os` / `app_version` / เวลาได้

- **ปิดรับโหวต (เมื่อสรุปผลแล้ว หรือ DLC ออกแล้ว):** เปิด **Table Editor → `surveys`** แล้วแก้ช่อง `is_open` ของ `dlc-songs-of-the-past` เป็น `false` (หรือรัน SQL ด้านล่าง):
  ```sql
  update public.surveys
  set is_open = false
  where id = 'dlc-songs-of-the-past';
  ```
  เมื่อปิดแล้ว ตัวแอปของผู้เล่นจะหยุดเด้ง popup อัตโนมัติทันที และปุ่ม **แบบสอบถาม** ใน Sidebar จะแสดงผลโหวตสรุปแบบอ่านอย่างเดียวให้ดูย้อนหลังได้
