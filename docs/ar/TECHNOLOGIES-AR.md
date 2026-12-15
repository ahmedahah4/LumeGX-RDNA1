# تحليل مشروع LumeGX / larp-amd لبطاقات RDNA 1

## نظرة عامة

**larp-amd لبطاقات RDNA 1** (واسم الواجهة **LumeGX**) طبقة توافق مكتوبة بـ **Rust**، تشغّل لعبة من جيل Xbox Series مباشرة على Windows من ملفات اللعبة التي يوفّرها المستخدم. المستودع لا يحتوي على أي ملفات من اللعبة.

- **سلسلة النسخ:** VIctory ← gamingwithhomie/larp ← iceboerg00/larp-amd ← هذا الفرع.
- **الهدف:** تشغيل اللعبة على بطاقات **AMD RX 5000 (RDNA 1)**، وجُرّب على **RX 5700 XT 8GB**. هذه البطاقات ليس فيها Mesh Shaders ولا Barycentrics ولا Ray Tracing.
- **الإصدار:** `1.0.7` (من ملف `VERSION`).

### كيف يعوّض المشروع ما ينقص البطاقة

| الميزة الناقصة | البديل | المفاتيح |
|---|---|---|
| Mesh Shaders | كل mesh shader يُترجم إلى compute shader يكتب مخرجاته في مخزن مؤقت اسمه "mesh records"، ثم يرسمها vertex shader خاص بالمشروع | `LARP_MESH_RECORDS`, `LARP_MESH_RECORDS_MB`, `LARP_MESH_RECORDS_BATCH` |
| Barycentrics | مرحلة geometry shader تكتب القيم التي يحتاجها الـ pixel shader | `LARP_BARYCENTRICS` |
| Ray Tracing 1.1 | الأشعة لا تصيب شيئًا، ويحل محل الإضاءة المرتدة "ambient fill" تقريبي | `LARP_RAY_QUERIES`, `LARP_AMBIENT_FILL` (0.15), `LARP_RT_MISS_SCALE` |
| تعليق الـ GPU (`DEVICE_HUNG`) | قراءة المؤشرات non-uniform كقيمة واحدة لكل wave | `LARP_PS_NONUNIFORM_FIRST_LANE` |

### الحالة الحالية (حسب الـ README)

- **الأداء:** من 13 إلى 20 fps في الشوارع، ومن 21 إلى 27 fps داخل المباني.
- **عنق الزجاجة:** المعالج رباعي الأنوية (i3-10105)، لأن تسجيل الأوامر يأخذ 140 إلى 160 ms من وقت المعالج في كل إطار، وأغلبه في ربط الموارد (binds).
- **مشاكل معروفة:**
  - ينخفض عدد الإطارات بعد تغيير إعدادات F10 حتى إعادة تشغيل اللعبة.
  - تعليق الـ GPU قد يُسقط Windows كله.
  - الإضاءة البديلة لـ Ray Tracing ضُبطت بالعين وليست دقيقة.

---

## بنية الكود (حوالي 268 ألف سطر Rust)

| المكوّن | الوظيفة |
|---|---|
| `crates/larp-gpu` (129 ملفًا) | أكبر جزء. يترجم أوامر D3D12.X إلى D3D12 على الجهاز. أكبر ملفاته `host.rs` و`draw.rs` و`rt.rs` و`shadow.rs` |
| `crates/larp-shader` | يحوّل shaders الـ Xbox (DXBC/DXIL/GFX10) إلى shaders للجهاز. أكبر ملف فيه `emit/lower.rs` (حوالي 16 ألف سطر) |
| `crates/larp-hle` | تنفيذ واجهات نظام Xbox: GameInput، يد PlayStation، الماوس، الحفظ، الصوت، XAsync |
| `crates/larp-loader` | يشغّل كود x86-64 الأصلي للعبة داخل نفس العملية |
| `crates/larp-pe` | تحليل ملفات PE32+ ومكتبات الـ imports |
| `crates/larp-formats` | صيغ الملفات: textures، BCPack، XMA2 |
| `crates/larp-game` | ما يخص اللعبة نفسها: الـ hooks، الإعدادات، الـ prompts |
| `crates/larp-pipeline` | تحويل البيانات دون اتصال (offline)، مع كاش مفتاحه المحتوى |
| `crates/larp-net` | التحميل والتحديث |
| `crates/larp-tracy` | قياس الأداء بـ Tracy |
| `crates/larp-core` | أدوات مشتركة: المسارات، السجلات، الترجمات، المفاتيح |
| `apps/larp` | أداة سطر الأوامر `larp.exe` (inspect, census, convert, run) |
| `apps/larp-launcher` | واجهة LumeGX الرسومية: الإعدادات والتحميل والتحديث |
| `shaders/replace` | ملفات HLSL بديلة تُترجم وقت البناء |
| `docs/` | التوثيق، وفيه سجل تحقيق تعليق الـ GPU وقياسات الأداء |
| `locales/` | ترجمات لـ 9 لغات |

---

## التقنيات المستخدمة

### 1. لغة البناء

- **Rust 1.98.1، إصدار 2024**، والهدف الوحيد `x86_64-pc-windows-msvc`. المشروع لـ Windows فقط.
- workspace فيه 11 مكتبة (crate) وتطبيقان.
- **C++** لجزأين فقط:
  - مكتبة **D3D12MA** (D3D12 Memory Allocator من AMD) في `crates/larp-gpu/d3d12ma/`.
  - ملف **NIS_Scaler.h** (NVIDIA Image Scaling).
- ثلاث صيغ بناء:
  - `release`: يستخدم **thin LTO** حتى يحصل inlining بين `larp-hle` و`larp-gpu`.
  - `diag`: release مع feature التشخيص `diagnostics`.
  - `tracy`: release مع قياس الأداء.

### 2. تشغيل كود اللعبة مباشرة (`larp-loader`)

هذا **ليس محاكيًا** (emulator). معالج Xbox Series هو Zen 2 بمعمارية x86-64، لذلك **يُنفَّذ كود اللعبة كما هو على المعالج**:

- ملف الـ PE الخاص باللعبة يُعدَّل بحيث يُعلَّم كـ **DLL**، وتُحذف نقطة الدخول وجدول الـ imports، وتُفصل الـ TLS callbacks. بعدها يحمّله محمّل Windows الطبيعي، فيتولى الـ relocation والـ TLS وجداول الـ unwind دون أن يشغّل أي كود من اللعبة.
- **Detours:** يُكتب `jmp rel32` في بداية الدالة الأصلية ليحوّل التنفيذ إلى دالة بديلة، مع إبقاء الدالة الأصلية قابلة للاستدعاء.
- **Thunks:** كل دالة مستوردة لم تُنفَّذ بعد تحصل على stub صغير مولَّد بالـ assembly (32 بايت)، يسجّل اسمها في السجل.
- **iced-x86** يفك تعليمات x86 للبحث داخل كود اللعبة.
- **Vectored Exception Handler** يلتقط التعليمات الخاصة بالكونسول وغير الموجودة على معالج الجهاز، مثل `clzero` على معالجات Intel. الحلقات المعروفة منها تُستبدل قبل تشغيل اللعبة بكود عادي يستخدم كتابات من 32 بايت.

### 3. تنفيذ واجهات نظام Xbox (HLE، في `larp-hle`)

المشروع يعيد كتابة واجهات النظام التي تستوردها اللعبة:
**XGameRuntime** و**XUser** و**XGameSave** و**XAsync** و**XStore** و**XMem** و**XPackage** و**XSystem** و**GameInput** و**DirectStorage** (`XCRDAPI.dll`) والصوت (APU) والشبكة.

- **الإدخال:** Raw Input للماوس، وXInput، و**HID مباشر** لأذرع PlayStation مثل DualSense عبر USB أو Bluetooth (بما فيه الاهتزاز).
- **الصوت:** WASAPI، مع فك ترميز **XMA2** (منقول عن `wmaprodec.c` في FFmpeg) و**Opus** عبر مكتبة `opus-pure`.

### 4. الرسوميات (`larp-gpu`، أكبر جزء في المشروع)

- يترجم **D3D12.X** (نسخة الكونسول من D3D12) إلى **D3D12 العادي** على الجهاز، مع **Agility SDK 1.620**.
- المشروع يُرجع حد كتابة الحزم في قوائم الأوامر إلى صفر، فيصبح كل أمر رسم من اللعبة استدعاءً يمر على الطبقة.
- **الذاكرة الموحّدة (UMA):** في الكونسول عنوان الـ GPU هو نفسه عنوان المعالج. الطبقة تحاكي ذلك بشيئين:
  - **Write-watch** لمعرفة الأجزاء التي كتبتها اللعبة.
  - **Shadow buffers** (نسخ ظل لموارد اللعبة).
  - ومع **Resizable BAR** تكتب الطبقة الـ heap الرسومي للعبة مباشرة في ذاكرة البطاقة (`LARP_FED_MAPPED`) بدل حوالي 3600 عملية نسخ في كل إطار.
- **D3D12MA** لإدارة ذاكرة الـ GPU، و**pager** خاص بالمشروع يحل محل مدير الذاكرة المتدفقة في اللعبة.
- تقنيات خاصة بـ RDNA1:
  - **Mesh records:** كل mesh shader يتحول إلى compute shader، ثم يرسم الناتج vertex shader خاص بالمشروع، والتنفيذ يتم بدفعات عبر `ExecuteIndirect`.
  - **Geometry shader** يعطي قيم الـ barycentrics للـ pixel shaders التي تحتاجها.
  - **Ray tracing فارغ:** الأشعة لا تصيب شيئًا، ويحل محل الإضاءة المرتدة **ambient fill** يُحسب على البطاقة في كل إطار من متوسط إضاءة الأسطح الظاهرة.
  - التعرّف على **جيل بطاقة AMD من معرّف PCI** وليس من خصائص التعريف (`amdgen.rs`).

### 5. ترجمة الـ Shaders (`larp-shader`، الجزء التقني الأعمق)

- يقرأ حاويات **DXBC/DXIL** الخاصة بالـ Xbox، وفيها جدول `XDAT` وكود **GFX10** مضغوط بـ zlib، وهو كود الآلة الأصلي لبطاقة RDNA.
- فيه **disassembler لـ GFX10** يطبع بصيغة SP3 الخاصة بـ AMD، ويتتبع مسار التنفيذ بدل القراءة الخطية للكود.
- يحوّل الكود إلى **IR** (تمثيل وسيط) خاص بالمشروع، فيه تحليل uniformity وwave وspill.
- **يكتب DXIL بنفسه:** يولّد LLVM 3.7 bitcode من الصفر في `emit/bitcode.rs` دون الاعتماد على DXC، ويحسب hash الحاوية بنفسه. أداة `dxil.dll` للتحقق (`IDxcValidator`) تُستخدم فقط في المعالجة المجمّعة دون اتصال.
- **Shader replacement:** ملفات HLSL مكتوبة يدويًا في `shaders/replace/` تُترجم وقت البناء من `apps/larp/build.rs`.
- **كاش على القرص** للترجمات والـ pipelines، ومفتاحه **BLAKE3** لمصادر المترجم نفسه، فأي تعديل على المترجم يُبطل الكاش تلقائيًا.

### 6. تقنيات الصورة والأداء

| التقنية | الاستخدام |
|---|---|
| **FSR 3.1** (FidelityFX API) | يحل محل FidelityFX الخاص بالكونسول، ويعترض المشروع 4 دوال من `amd_fidelityfx_loader_xbox.dll` |
| **DLSS / DLSS-FG** (NGX، وHelixSR Preset K) | بديل للبطاقات التي تدعمه |
| **XeSS FG** و**XeLL** | توليد إطارات من Intel |
| **NIS** | Sharpening/scaling من NVIDIA |
| **AMD Anti-Lag 2** عبر `amdxc64.dll` | تقليل زمن الاستجابة |
| **NVIDIA Reflex** | نفس الغرض على NVIDIA |
| **HDR** وexposure | تحكم بالإضاءة |

### 7. فك ضغط البيانات

- **BCPack:** فك ضغط textures الكونسول، وهو مبني على **rANS** بـ 12 أو 16 مسارًا متوازيًا، ومكتوب من الصفر.
- **zlib-rs:** zlib بلغة Rust فقط، يستخدم AVX2 أو SSE4.2 حسب المعالج.
- **DirectStorage:** مجموعة عمّال (worker pool) بنظام round-robin موزون حسب الأولوية، كما يعمل عتاد الكونسول.

### 8. التشخيص والقياس

- **tracing** و**tracing-subscriber** للسجلات.
- **Tracy profiler** كـ feature اختياري، بدون call stacks (من `.cargo/config.toml`).
- **DRED** (بيانات انهيار الـ device) وNVIDIA **Aftermath** كـ feature.
- **PIX** markers.
- عدّادات زمنية:
  - `LARP_CARD_TIMES`: وقت البطاقة لكل pass.
  - `LARP_RECORD_TIMES`: وقت المعالج في أوامر الطبقة.
  - `LARP_PHASE_COUNTS`: الأعداد والأوقات لكل مرحلة رسم في اللعبة.
- مئات المفاتيح من نوع `LARP_*` لتجربة كل تغيير بشكل منفصل (A/B).

### 9. التطبيقات

- **`larp.exe`:** أداة سطر أوامر مبنية بـ **clap**، ومخصِّص الذاكرة **mimalloc**. فيها أيضًا أوامر مثل `nv-profile` و`zip-logs`.
- **`larp-launcher`:** واجهة رسومية مبنية بـ **egui** (حسب `ui.rs`) بثيم داكن، بدل سكربت `launcher.ps1` القديم، مع ترجمات لـ 9 لغات.
- **`larp-net`:** بدون مكتبات شبكة خارجية:
  - التحميل عبر **WinHTTP**.
  - SHA-256 عبر **CNG**.
  - التحقق من التوقيع (**Authenticode**) عبر WinTrust.
  - فك ملفات zip بأداة `tar` الموجودة في Windows.

### 10. المكتبات الخارجية الأساسية

| المكتبة | الاستخدام |
|---|---|
| `windows` / `windows-sys` | كل واجهات Win32 وD3D12 وDXGI |
| `iced-x86` | فك تعليمات x86-64 |
| `object` | قراءة PE وCOFF |
| `blake3` | مفاتيح الكاش والـ hashes |
| `zlib-rs` | فك ضغط zlib |
| `opus-pure` | فك ترميز Opus |
| `memchr` | بحث سريع في البايتات |
| `clap` | سطر الأوامر |
| `mimalloc` | مخصّص الذاكرة |
| `tracing` | السجلات |
| `anyhow` / `thiserror` | معالجة الأخطاء |
| `walkdir` | المرور على الملفات |
| `cc` و`syn` و`quote` (وقت البناء) | ترجمة C++ وتوليد كود |

---

## الخلاصة

- **المعمارية:** تنفيذ مباشر للكود (native) مع HLE للنظام، وليست محاكاة. الكود يعمل كما هو، والطبقة تترجم ما يختلف فقط: واجهات النظام، والـ GPU، والـ shaders.
- **أصعب الأجزاء تقنيًا:** كتابة DXIL bitcode من الصفر، وترجمة GFX10، وmesh records على RDNA1.
- **الاعتماد الخارجي قليل جدًا:** أغلب الصيغ (XMA وBCPack وDXIL) مكتوبة يدويًا، والباقي واجهات Windows الأصلية.
- **عنق الزجاجة الحالي:** المعالج. تسجيل أوامر الرسم وربط الموارد يأخذ 140 إلى 160 ms من وقت المعالج في كل إطار على i3-10105.

## التشغيل على RX 5700 XT (ملخص)

1. البناء: `cargo build --release -p larp`. يترجم أيضًا الـ shaders البديلة إلى `target\shader-replace`.
2. ضع `D3D12Core.dll` و`d3d12SDKLayers.dll` (الإصدار 1.620) في `target\release\D3D12\`.
3. ضع ملفات `amd_fidelityfx_*_dx12.dll` الثلاثة في `target\release\fsr\`.
4. (اختياري) فعّل Resizable BAR من الـ BIOS، ومعه القيمة `KMD_EnableReBarSupport` = 1 في الـ registry.
5. التشغيل:
   ```powershell
   .\play-rx5700xt.cmd "C:\path\to\game_scarlett_master.exe"
   ```
   يعمل كـ Series S، بميزانية تدفق 2500 MB، و`LARP_PIPELINE_HOLD=drawn`، وعاملين للـ pipelines في الخلفية، و4 عمّال لـ DirectStorage.
