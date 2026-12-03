# Architecture · الخطة

## المراحل
| # | المحتوى |
|---|---------|
| 1 | Steam (حسابين أو أكثر) + Epic + Rockstar: فحص، مكتبة موحّدة، تبديل حساب ستيم تلقائي، تشغيل |
| 2 | GOG، EA app، Ubisoft Connect، Battle.net، Xbox + أغلفة رسمية (SteamGridDB) |
| 3 | المودات لأول لعبتين/ثلاث: تصفح، تثبيت، تفعيل/تعطيل، حذف نظيف |
| 4 | توسيع دعم المودات لألعاب أكثر |

## تعدد حسابات ستيم (المرحلة ١)
ستيم يسمح بحساب واحد مسجّل في نفس الوقت. كثير من اللاعبين عندهم ألعاب موزّعة على أكثر من حساب، وأحياناً حساب محظور في لعبة معيّنة، فمشاركة العائلة (Steam Families) ما تنفع: لازم اللعبة تشتغل من حساب يملكها ومسموح فيها.

عند تشغيل لعبة مالكها ليس الحساب النشط:
1. إغلاق ستيم (`steam.exe -shutdown`) وانتظار خروجه.
2. ضبط `HKCU\Software\Valve\Steam\AutoLoginUser` على اسم الحساب، وتعليمه `MostRecent` في `config/loginusers.vdf`.
3. تشغيل ستيم (يدخل تلقائياً بالجلسة المحفوظة).
4. `steam://rungameid/<appid>`.

- الشرط: كل حساب سُجّل دخوله مرة بخيار «تذكرني».
- لا تُقرأ ولا تُحفظ أي كلمة مرور.
- معرفة ألعاب كل حساب: Steam Web API `GetOwnedGames` لكل SteamID، مع الملفات المحلية للألعاب المثبتة.
- الحسابات تُكتشف تلقائياً من `loginusers.vdf` (الاسم والصورة من `config/avatarcache`)، والحساب الأساسي = اللي يملك أكثر ألعاب (قابل للتغيير).
- قواعد الحساب لكل لعبة (من صفحة اللعبة ← «حساب التشغيل»): «شغّلها دايماً من…» و«لا تشغّلها أبداً على…». كل أجزاء Call of Duty تشترك بقاعدة وحدة (`group:cod`).
- قاعدة الأمان: لعبة عليها قاعدة منع ما تشتغل أبداً على الحساب الممنوع، ويُعاد التحقق من الحساب المسجّل فعلياً قبل التشغيل مباشرة (`accounts/rules.rs` + `platforms/steam.rs`).
- تلميح ذكي: مع مفتاح Web API، `GetPlayerBans` يعلّم الحساب اللي عليه حظر لعبة (ستيم ما يحدد أي لعبة، فالقاعدة تبقى اختيار المستخدم).

## المنصات
| المنصة | الاكتشاف | التشغيل |
|---|---|---|
| Steam | `libraryfolders.vdf` + `appmanifest_*.acf`، `loginusers.vdf` | `steam://rungameid/ID` |
| Epic | `ProgramData\Epic\EpicGamesLauncher\Data\Manifests\*.item` | `com.epicgames.launcher://apps/...?action=launch` |
| Rockstar | Registry `HKLM\SOFTWARE\WOW6432Node\Rockstar Games` | Rockstar Launcher |
| GOG | Registry + قاعدة GOG Galaxy | ملف اللعبة مباشرة |
| EA / Ubisoft / Battle.net | Registry + ملفات المنصة | روابط المنصة |
| Xbox | حزم التطبيقات (AppX) | `shell:AppsFolder` |

## المودات (المرحلة ٣)
- المصادر: mod.io وThunderstore (تنزيل مباشر)، Nexus Mods (مفتاح API للمستخدم؛ الحساب المجاني عبر زر Mod Manager Download → رابط `nxm://` يستقبله Rallyport).
- التثبيت: المودات تُحفظ في مجلد تجهيز وتُربط بملفات اللعبة، فالتعطيل والحذف يرجّعان الملفات كما كانت.
- قواعد خاصة لكل لعبة: مجلد الهدف، المحمّل المطلوب (ScriptHookV، Cyber Engine Tweaks، ModEngine2…)، ترتيب التحميل.
- الألعاب الأونلاين (GTA Online، Call of Duty، CS2، Fortnite): تُعلَّم وتُمنع المودات فيها لتجنب الحظر.
