# ARGVUS Web Apps

लॉन्चर से Web Apps खोलें या नीचे दिए गए कमांड का उपयोग करें। एक नाम और HTTP या HTTPS पता देकर सहेजें। सहेजे गए ऐप खोजे, खोले, बदले और हटाए जा सकते हैं।

नीचे दिए कमांड से कंट्रोल सेंटर में Web Apps के लिए GTK या TUI चुनें।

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

स्वचालित चयन पहले संगत डिफ़ॉल्ट ब्राउज़र और फिर किसी अन्य स्थापित ब्राउज़र का उपयोग करता है। आइकन साइट, फ़ाइल, चित्र के URL या थीम से चुनें। साझा प्रोफ़ाइल मौजूदा सत्र उपयोग करती है। अलग प्रोफ़ाइल में कुकी और सेटिंग अलग रहती हैं। उसका डेटा मिटाने के लिए अलग पुष्टि चाहिए।

[English reference](../../../en/components/argvus-web-apps/index.md)
