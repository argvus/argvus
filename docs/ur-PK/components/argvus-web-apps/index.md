# ARGVUS Web Apps

لانچر سے Web Apps کھولیں یا نیچے دی گئی کمانڈ استعمال کریں۔ ایک نام اور HTTP یا HTTPS پتا درج کر کے محفوظ کریں۔ محفوظ ایپس تلاش، کھول، تبدیل یا ہٹا سکتے ہیں۔

نیچے دی گئی کمانڈ سے کنٹرول سینٹر میں Web Apps کے لیے GTK یا TUI منتخب کریں۔

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

خودکار انتخاب موافق طے شدہ براؤزر کو ترجیح دیتا ہے اور ضرورت پر دوسرا نصب شدہ براؤزر استعمال کرتا ہے۔ آئیکن سائٹ، فائل، تصویر کے پتے یا تھیم سے منتخب کیا جا سکتا ہے۔ مشترکہ پروفائل موجودہ سیشن استعمال کرتا ہے۔ علیحدہ پروفائل کوکیز اور سیٹنگز الگ رکھتا ہے۔ اس کا ڈیٹا مٹانے کے لیے الگ تصدیق درکار ہے۔

[English reference](../../../en/components/argvus-web-apps/index.md)
