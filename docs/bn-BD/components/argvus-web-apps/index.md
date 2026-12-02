# ARGVUS Web Apps

লঞ্চার থেকে Web Apps খুলুন অথবা নিচের কমান্ড ব্যবহার করুন। একটি নাম ও HTTP বা HTTPS ঠিকানা দিয়ে সংরক্ষণ করুন। অ্যাপ খুঁজতে, খুলতে, সম্পাদনা করতে বা সরাতে পারেন।

নিচের কমান্ড দিয়ে কন্ট্রোল সেন্টারে Web Apps-এর জন্য GTK বা TUI বেছে নিন।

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

স্বয়ংক্রিয়ভাবে প্রথমে সিস্টেমের সামঞ্জস্যপূর্ণ ডিফল্ট ব্রাউজার, তারপর অন্য ইনস্টল করা ব্রাউজার ব্যবহৃত হয়। সাইট থেকে আইকন নেওয়া যায়, অথবা ফাইল, ছবির URL বা থিম আইকন বেছে নিন। ভাগ করা প্রোফাইলে আগের সেশন থাকে। আলাদা প্রোফাইল কুকি ও সেটিংস আলাদা রাখে। প্রোফাইলের ডেটা মুছতে পৃথক নিশ্চিতকরণ লাগে।

[English reference](../../../en/components/argvus-web-apps/index.md)
