# خطة نقل التحسينات من المشاريع الشقيقة إلى LumeGX-RDNA1

بدأت الخطة في 2026-12-14. المصادر في `E:\port\projects` و`E:\port\mesh-refs`، والتحليل الكامل في `FORKS-ANALYSIS-AR.md`.

القاعدة: يُنقل **التصميم** لا الكود حرفيًا. لا يُبنى أي كود C/C++ من المستودعات الغريبة، وكل تغيير يأتي ومعه اختبار ومفتاح لإطفائه.

## ✅ تم

| # | التحسين | المصدر | المكان | المفتاح |
|---|---|---|---|---|
| 1 | LOD تلقائي حسب عدد الإطارات | kestrel-next (الفكرة) | `larp-hle/src/settings.rs` `mod lod_auto` | `LARP_LOD_AUTO_FPS=30`، `LARP_LOD_AUTO_MIN` (مطفأ افتراضيًا) |
| 2 | انتظار قصير للـ pager بدل استهلاك نواة كاملة عند امتلاء ذاكرة الكارت | vodka/larpcity `#3746` | `larp-gpu/src/pager.rs` `mod refusal` | `LARP_PAGER_BACKOFF=0` يطفئه (مفعّل افتراضيًا) |
| 3 | root constants: إرسال الكلمات التي تغيّرت فقط | vodka 0.5.0 | `larp-gpu/src/draw.rs` `Sent::constants` | — (لا تغيير في المعنى) |
| 4 | بناء x86-64-v3 مع fat LTO | ReVive، vodka | `build-rx5700xt.cmd` | `thin` للبناء الأسرع |
| 6 | **Software RT، المرحلة 2:** بناء الـ BVH بـ builder الكونسول نفسه على الكارت (`SOFTWARE-RT-EVAL-AR.md`) | Microsoft Fallback Layer (الفكرة) | `larp-gpu/src/bvh.rs` `console_bvh`، `pipeline.rs`، `apps/larp/src/run.rs` | `LARP_CONSOLE_BVH=1` (تجريبي، مطفأ)؛ `LARP_EMPTY_WALKS=0` لتتبّع الأشعة فعلًا |
| 5 | 4 عمّال pipelines للمعالجات التي فيها 12 thread أو أكثر | — | `play-rx5700xt.cmd` | `LARP_PIPELINE_BACKGROUND_THREADS` |
| 7 | نسخ ذاكرة اللعبة بـ AVX2 (128 بايت في كل لفة) | vodka 0.5.0 | `larp-gpu/src/safecopy.rs` | `LARP_COPY_AVX2=0` يطفئه |
| 8 | كاش `byte_views`: الـ view المصنوع مرة في نفس الـ list يُعاد استخدامه | vodka 0.5.0 | `larp-gpu/src/draw.rs` `view_entry` | `LARP_BYTE_VIEWS=0` |
| 9 | MRU في `HostList::uses`: تكرار نفس استخدام الـ texture بلا قفل | vodka 0.5.0 | `larp-gpu/src/host.rs` | `LARP_USED_LATELY=0` |
| 10 | `resource::hosted` بلا قفل بعد صنع النسخة (`OnceLock`) | vodka 0.5.0 | `larp-gpu/src/resource.rs` | — (بلا تغيير في المعنى) |
| 11 | `WaitOnAddress` بدل نوم 1ms عند قراءة descriptor أثناء كتابته | vodka 0.5.0 | `larp-gpu/src/descriptor.rs` | `LARP_STRIPE_PARK=0` |

البنود 7 إلى 11 أُضيفت في 2026-12-14، ولم تُقَس في اللعبة بعد. الـ exe قبلها: `target\release\larp.before-vodka-cpu.exe`.

## ⏳ مؤجَّل، مع السبب

| التحسين | المصدر | سبب التأجيل | الشرط للبدء |
|---|---|---|---|
| heapfeed مقسوم إلى 8 أجزاء (`#3859`) | vodka 0.4.14 | إعادة كتابة كبيرة (5042 سطرًا مقابل 1761) بترتيب كتابة دقيق، ومشروعك يكتب الـ heap مباشرة في ذاكرة الكارت (ReBAR) | قياس بـ `LARP_RECORD_TIMES` يُظهر انتظارًا على قفل الـ FEED |
| باقي حزمة VODKA 0.5.0: command lists مؤجلة بعدة threads، والمسار السريع بلا قفل في `HostHeap::make_from` (مشروعك يعلّم الـ slot قبل كتابته، فيحتاج علامة `made_ready` في كل المسارات) | vodka | تغييرات عميقة في التسجيل، ومشروعك فيه أصلًا 8 recording threads وتجاهل للـ binds المكررة | قياس الـ binds (86 ms على i3) على i5-12400F |
| libdeflate | vodka، ReVive | كود C من مستودع غير موثوق (يجب جلبه من المصدر الرسمي)؛ فك الضغط حوالي 5% فقط، ومشروعك يحفظ الملفات المفكوكة على القرص | إذا ظهرت DirectStorage في القياس |
| fast-math على AMD (`FAST_FP` 0x19) | vodka-rdna | يحسّن الـ GPU بنسبة 8 إلى 15%، والعائق المعالج؛ وسبّب بقعًا سوداء في الظلال على AMD من قبل | إذا صار الـ GPU هو العائق بعد تحسينات المعالج |
| PGO | vodka | يحتاج تشغيلًا مُجهّزًا للقياس ثم إعادة البناء | بعد تجربة `build-rx5700xt.cmd` |
| kn-recomp (دوال اللعبة بـ AVX2) | kestrel-next | يعدّل كود اللعبة نفسه، والخطر عالٍ | — |
| رسم mesh records بعدد العناصر الفعلي مع compaction | MSFallback، Lichii | يحسّن الـ GPU فقط | كما في fast-math |

## طريقة القياس

```
set LARP_RECORD_TIMES=1
set LARP_CARD_TIMES=1
play-rx5700xt.cmd "E:\Grand Theft Auto VI\game_scarlett_master.exe"
```

نسخة احتياطية من الـ exe الأصلي: `target\release\larp.plain.exe`.
