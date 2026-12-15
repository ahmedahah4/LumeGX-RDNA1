# ملف المواصفات الهندسية للتجميعة (Hardware Technical Dossier)

مرجع ثابت لمواصفات الجهاز الذي يُطوَّر ويُشغَّل عليه مشروع LumeGX-RDNA1.

يفصل الملف بين أربعة أشياء:
- **المواصفات العتادية:** ما تدعمه القطعة فعليًا.
- **التقنيات المدعومة:** المعايير والواجهات والخصائص المتاحة.
- **إمكانيات الاستخدام:** ما يمكن تنفيذه على الجهاز.
- **التكامل:** كيف تعمل القطع معًا، وعلاقتها بالمشروع (القسم 12).

| القطعة | الموديل |
|---|---|
| كارت الشاشة | Sapphire PULSE Radeon RX 5700 XT 8GB |
| المعالج | Intel Core i5-12400F |
| اللوحة الأم | MSI PRO H610M-E DDR4 |
| الذاكرة | DDR4 16GB (2×8GB) 3200MT/s |
| التخزين | NVMe M.2 SSD (الموديل غير محدد) |
| مزود الطاقة | 650W (الموديل غير محدد) |
| تبريد المعالج | تبريد هوائي (الموديل غير محدد) |
| نظام التشغيل | Windows 11 |

---

## 1. كارت الشاشة: Sapphire PULSE Radeon RX 5700 XT

**AMD RDNA 1 · Navi 10 · 7nm**

### المواصفات الأساسية

| الخاصية | المواصفات |
|---|---|
| GPU Architecture | RDNA 1 |
| GPU Codename | Navi 10 XT |
| Manufacturing Process | TSMC 7nm |
| Transistors | 10.3 Billion |
| Die Size | 251 mm² |
| Compute Units | 40 |
| Stream Processors | 2,560 |
| Texture Units | 160 |
| Render Output Units | 64 |
| Base Clock | 1670 MHz |
| Game Clock | 1815 MHz |
| Boost Clock | Up to 1925 MHz |
| FP32 Compute | حوالي 9.86 TFLOPS عند Boost |
| FP16 Compute | حوالي 19.71 TFLOPS نظريًا |

المواصفات والترددات خاصة بإصدار Sapphire Pulse نفسه، وليست لإصدار Reference.

### نظام الذاكرة الرسومية

| الخاصية | القيمة |
|---|---|
| السعة | 8GB GDDR6 |
| عرض الناقل | 256-bit |
| معدل البيانات الفعلي | 14 Gbps |
| عرض النطاق | 448 GB/s |

الحساب النظري: `14 × 256 ÷ 8 = 448 GB/s`

### المعمارية الداخلية RDNA 1

| الوحدة | الوظيفة |
|---|---|
| Compute Units | تنفيذ الحسابات الرسومية |
| Stream Processors | تنفيذ عمليات الـ Shader |
| SIMD32 | المعالجة المتجهية (Wave32، مع دعم Wave64) |
| Scalar ALU | العمليات العددية |
| Texture Units | قراءة ومعالجة الخامات |
| ROPs | إخراج البكسلات |
| L0 Instruction Cache | تخزين تعليمات الشيدرز |
| L1 Cache | تسريع الوصول إلى البيانات |
| L2 Cache | مشاركة البيانات وتقليل الوصول للذاكرة |
| Command Processor | استقبال أوامر الرسم وإدارتها |
| Geometry Engine | معالجة مراحل الهندسة |
| Primitive Processing | معالجة العناصر الهندسية |
| Asynchronous Compute | جدولة الأعمال الحسابية المتزامنة وتنفيذها |

**الحسابات المدعومة:** FP32، FP16، INT32، Vector Processing، Scalar Processing، Compute Shader Workloads، Parallel Processing، Asynchronous Compute.

### واجهات الرسوميات والحوسبة

| الواجهة | الدعم |
|---|---|
| DirectX 12 / Direct3D 12 | مدعوم (Feature Level 12_1) |
| Vulkan | مدعوم |
| OpenGL 4.6 | مدعوم |
| OpenCL 2.0 | مدعوم |
| Shader Model | **6.8** مع التعريفات الحديثة وAgility SDK (حسب README المشروع). المصادر القديمة تذكر 6.4 أو 6.5 |
| Resource Binding | Tier 3 |

**تقنيات الرسم:** Hardware Rasterization، Vertex/Pixel Shaders، Geometry Shaders، Hull/Domain Shaders (Tessellation)، Compute Shaders، Indirect Draw (`ExecuteIndirect`)، Multi-Draw حسب الـ API والتنفيذ، Asynchronous Compute.

### تقنيات AMD المدعومة

| التقنية | الوظيفة |
|---|---|
| Radeon Anti-Lag | تقليل التأخير بين الإدخال والعرض |
| Radeon Boost | تغيير دقة العرض ديناميكيًا في الألعاب المدعومة |
| Radeon Image Sharpening | تحسين وضوح الصورة |
| AMD FreeSync / FreeSync 2 HDR | مزامنة معدل تحديث الشاشة مع الإطارات |
| AMD FidelityFX | مجموعة تقنيات معالجة الرسوميات وتحسينها |
| FSR | دعم إصدارات FSR المتوافقة مع اللعبة |
| Radeon Rays / True Audio Next | تتبع الأشعة على الـ Compute، والصوت عبر الـ GPU |
| Radeon Software / WattMan | الإدارة والتحكم في الأداء |
| Radeon VR Ready Premium | الواقع الافتراضي |

### خصائص Sapphire Pulse الخاصة

| التقنية | وظيفتها |
|---|---|
| Dual-X Cooling | تصميم تبريد Sapphire |
| Dual Fan، Two-Ball Bearing | مروحتان بمحامل كروية |
| Dual BIOS | نظاما BIOS |
| Quick Connect Fan | سهولة فك المراوح وتوصيلها |
| Power Fuse | حماية كهربائية |
| Robust VRM Cooling، Memory Cooling | تبريد دوائر الطاقة والذاكرة |
| Tough Metal Backplate | ظهر معدني |
| Intelligent Fan Control IV، Precision Fan Control | تحكم ذكي ويدوي في المراوح |
| TriXX، TriXX Boost | برنامج إدارة الكارت، وتحسين الأداء عبر تقليل الدقة مع زيادة الحدة |

### مخارج العرض

| الخاصية | الدعم |
|---|---|
| أقصى عدد شاشات | 4 |
| HDMI | HDMI 2.0b، حتى 4096×2160 @ 60Hz |
| DisplayPort | 3 × DP 1.4، حتى 5120×2880 @ 60Hz |
| DSC | مدعوم |
| HDR | مدعوم |
| FreeSync | مدعوم |

### الفيديو والوسائط (VCN 2.0)

- فك الترميز والترميز لـ H.264/AVC وH.265/HEVC.
- فك ترميز VP9.
- تسريع تشغيل الفيديو ومعالجته عبر الـ GPU.
- بث حتى 8K حسب الترميز والإعدادات.

---

## 2. المعالج: Intel Core i5-12400F

**Alder Lake · Golden Cove · Intel 7**

### المواصفات الأساسية

| الخاصية | القيمة |
|---|---|
| Architecture | Alder Lake (Monolithic) |
| P-Cores / E-Cores | 6 / 0 |
| Threads | 12 |
| Base / Max Turbo | 2.50 GHz / 4.40 GHz |
| L2 Cache | 7.5MB (1.25MB لكل نواة) |
| L3 Cache | 18MB مشتركة |
| Manufacturing | Intel 7 |
| Socket | LGA1700 |
| Base Power / Max Turbo Power | 65W / 117W |
| Tjunction | 100°C |
| رسوميات مدمجة | لا يوجد (حرف F) |

### قدرات أنوية Golden Cove

Out-of-Order Execution، Branch Prediction، Speculative Execution، Superscalar Execution، Hyper-Threading، Hardware Prefetching، SIMD Processing، Vector/Integer/Floating Point Arithmetic، Hardware Virtualization.

### Cache Hierarchy

| المستوى | المواصفات |
|---|---|
| L1 Data | 48KB لكل نواة |
| L1 Instruction | 32KB لكل نواة |
| L2 | 1.25MB لكل نواة |
| L3 | 18MB مشتركة |

### مجموعات التعليمات (ISA)

x86-64 (Intel 64)، SSE4.1، SSE4.2، **AVX2**، **FMA**، AES-NI، تعليمات الـ Virtualization.

**AVX2** يعالج بيانات متجهية بعرض 256-bit، ويمكن استغلاله في: فك ضغط الخامات، معالجة الهندسة، عمليات المصفوفات، تحويل البيانات، معالجة الصور، الفيزياء، الخوارزميات المتجهية. ويكمّله **FMA** بعمليات الضرب والجمع في خطوة واحدة.

> **ملاحظة للمشروع:** المعالج لا يدعم تعليمة `clzero` الخاصة بـ AMD Zen، لذلك يستبدلها المشروع بكود عادي، وهذا مفعّل افتراضيًا (`LARP_CLZERO_NATIVE`). أما `zlib-rs` فيستخدم AVX2 هنا تلقائيًا.

### تقنيات Intel

| التقنية | الاستخدام |
|---|---|
| Turbo Boost 2.0 | رفع التردد تلقائيًا |
| Hyper-Threading | 12 مسار تنفيذ منطقي |
| Speed Shift / SpeedStep | إدارة التردد والطاقة |
| DL Boost / GNA 3.0 | تسريع بعض أعباء التعلم العميق والذكاء الاصطناعي |
| AES-NI | تسريع التشفير |
| VT-x / VT-d / EPT | المحاكاة الافتراضية وتوجيه أجهزة الإدخال والإخراج |
| VMD | إدارة وحدات التخزين المدعومة |
| CET | حماية تدفق تنفيذ التعليمات |

### الذاكرة والاتصال

| الخاصية | القيمة |
|---|---|
| DDR4 / DDR5 | حتى 3200 / 4800 MT/s |
| Memory Channels | 2 |
| Max Memory Bandwidth | 76.8 GB/s (مع DDR5) |
| PCIe | Gen 5 + Gen 4 من المعالج، و20 مسارًا كحد أقصى |
| DMI | 4.0 ×8 |

---

## 3. اللوحة الأم: MSI PRO H610M-E DDR4

### المواصفات

| الخاصية | المواصفات |
|---|---|
| Chipset | Intel H610 |
| Socket | LGA1700 |
| Form Factor | Micro-ATX (حوالي 236 × 200 mm) |
| CPU Support | الجيل 12 و13 و14 من Intel حسب الـ BIOS |
| Memory | DDR4، فتحتا DIMM، حتى 64GB، Dual Channel، DDR4-3200 رسميًا |
| PCIe x16 | PCIe 4.0 (من المعالج) |
| PCIe x1 | PCIe 3.0 (من الـ Chipset) |

### تقنيات اللوحة

| التقنية | الوظيفة |
|---|---|
| Core Boost | تصميم توصيل الطاقة للمعالج |
| Memory Boost | تصميم مسارات إشارات الذاكرة |
| Steel Armor | تقوية منفذ كارت الشاشة |
| EZ Debug LED | مؤشرات تشخيص الإقلاع |

### التخزين والاتصال

- **M.2:** منفذ Key M بواجهة PCIe 3.0 x4، يدعم NVMe وM.2 SATA، والأحجام 2242/2260/2280.
- **SATA:** 4 منافذ SATA III بسرعة 6Gb/s.
- **USB:** منفذا USB 3.2 Gen 1 Type-A خلفيان، ومنفذان آخران عبر الهيدر الأمامي. 4 منافذ USB 2.0 خلفية، و4 أخرى عبر الهيدرات الأمامية.

| الخاصية | المواصفات |
|---|---|
| Ethernet | Realtek RTL8111H، 1Gbps |
| Audio | Realtek ALC897، 7.1 Channel HD Audio |
| RGB Header | 4-pin |
| TPM | هيدر TPM 2.0 |
| Fan Headers | 1 CPU + 2 System |

**BIOS:** UEFI، مراقبة العتاد، التحكم في المراوح، Clear CMOS، دعم ملفات A-XMP حسب الإصدار، و**Resizable BAR** (عبر خيار Above 4G Decoding / Re-Size BAR في الإصدارات الداعمة).

---

## 4. الذاكرة: DDR4 16GB (2×8GB) 3200MT/s

| الخاصية | القيمة |
|---|---|
| Total Capacity | 16GB (وحدتان × 8GB) |
| Memory Type | DDR4 |
| Data Rate | 3200 MT/s |
| Operating Clock | 1600 MHz |
| Channels | Dual Channel |
| Theoretical Bandwidth | 51.2 GB/s |

الحساب: `3200 × 8 × 2 = 51,200 MB/s`. هذا الرقم صحيح فقط إذا تعرّف الجهاز على الوحدتين في وضع Dual Channel.

**خصائص DDR4:** Double Data Rate، Burst Transfers، Bank Groups، Multiple Banks، Row Activation، Column Access، Refresh، SPD، معايير JEDEC، ملفات XMP عند تفعيلها.

### استخدام الذاكرة في المشروع

| المجال | الوظيفة |
|---|---|
| ذاكرة اللعبة نفسها | ذاكرة الكونسول الموحّدة تُحاكى من ذاكرة الجهاز (`xmem`) |
| النسخ الظل وذاكرة الرفع | تجهيز البيانات للـ GPU (shadow buffers وstaging) |
| فك الضغط | عمّال DirectStorage (zlib وBCPack) |
| ترجمة الشيدرز والـ Pipelines | بيانات التجميع والكاش |
| البث | إدارة البيانات المحمّلة |

---

## 5. التخزين: NVMe M.2 SSD

المؤكد هو نوع الاتصال فقط: NVMe M.2. عند تركيبه في منفذ اللوحة تكون الواجهة **PCIe 3.0 x4**، أي حتى حوالي 3.9 GB/s نظريًا.

| التقنية | الوظيفة |
|---|---|
| NVMe | بروتوكول تخزين منخفض الحمل |
| PCIe | اتصال مباشر عالي السرعة |
| Queue Management / Multiple Queues | إدارة أوامر متوازية |
| TRIM، Garbage Collection، Wear Leveling | إدارة المساحة وعمر الخلايا |
| SMART | مراقبة الحالة |
| ECC | تصحيح الأخطاء حسب المتحكم |

**الاستخدام في المشروع:** بث أصول اللعبة (ملفات `.rpf` عبر DirectStorage)، كاش الشيدرز والـ Pipelines، الصور المحضّرة، ملفات بناء المشروع، الملفات المؤقتة.

السرعات وحجم الكاش ونوع المتحكم والـ NAND تعتمد على موديل الـ SSD.

---

## 6. مزود الطاقة: 650W

المؤكد هو التصنيف الاسمي 650W فقط.

| خط الطاقة | الاستخدام |
|---|---|
| +12V | كارت الشاشة والمعالج ومكونات الطاقة |
| +5V | بعض وحدات التخزين وUSB والدوائر |
| +3.3V | دوائر اللوحة وبعض المكونات |
| +5VSB | طاقة الاستعداد (Standby) |

**خصائص شائعة يمكن توثيقها حسب الموديل:** Active PFC، حماية OVP وUVP وOCP وOPP وSCP وOTP، Ripple Suppression، DC-to-DC Conversion، شهادة 80 PLUS، كابلات Modular. هذه قائمة عامة وليست تأكيدًا لما في جهازك.

---

## 7. تبريد المعالج: تبريد هوائي

**المكونات المعتادة:** زعانف ألومنيوم، أنابيب حرارية (Heat Pipes)، قاعدة نحاسية أو تلامس مباشر، مروحة PWM، معجون حراري.

**طريقة العمل:**
1. تنتقل الحرارة من سطح المعالج إلى قاعدة المشتت.
2. تنتقل عبر الأنابيب الحرارية.
3. تتوزع على زعانف الألومنيوم.
4. تحرّك المروحة الهواء خلال الزعانف.
5. تخرج الحرارة مع هواء الكيسة.

يمكن ربط سرعة المروحة بحرارة المعالج عبر Fan Curve في الـ BIOS.

---

## 8. نظام التشغيل: Windows 11

| التقنية | الاستخدام |
|---|---|
| DirectX 12 + Agility SDK | الرسوميات. المشروع يحتاج Agility SDK 1.620 |
| Vulkan | واجهة رسومية بديلة |
| WDDM / DXGI | تعريفات العرض وإدارة موارده |
| DirectCompute | الحسابات عبر الـ GPU |
| DirectStorage | مسارات تحميل الأصول |
| HAGS | جدولة الـ GPU بواسطة العتاد |
| WSL2 / Hyper-V / Windows Sandbox | Linux والمحاكاة الافتراضية والبيئات المعزولة |
| NTFS / PowerShell / Windows SDK | نظام الملفات والأتمتة وأدوات التطوير (منها `dxc` لبناء الشيدرز البديلة) |

---

## 9. التكامل بين المكونات (Hardware Data Flow)

```
Windows 11 / التطبيق
  DirectX 12 · Vulkan · Windows APIs
        │
Intel Core i5-12400F  (6C/12T · AVX2)
  منطق اللعبة · تسجيل أوامر الرسم · تجهيز الأصول · الجدولة
        │  DDR4 Dual Channel · 51.2 GB/s
RAM 16GB
        │  PCIe 4.0 x16 (~32 GB/s في كل اتجاه)
Sapphire RX 5700 XT  (40 CU · 9.86 TFLOPS)
  Compute · Rasterization · Texture · Geometry · Video
        │  448 GB/s
GDDR6 8GB

NVMe M.2 SSD  ── PCIe 3.0 x4 (عبر اللوحة) ──►  الأصول · الكاش · المشاريع
```

---

## 10. مجالات الاستخدام الممكنة

| المجال | الإمكانيات |
|---|---|
| Game Development | Unity، Unreal Engine |
| Graphics Programming | DirectX 12، Vulkan، OpenGL |
| GPU Compute | OpenCL، Compute Shaders |
| CPU Optimization | AVX2، Multithreading |
| 3D Rendering | Rasterization، Shaders |
| Geometry Processing | Vertex، Tessellation، Compute |
| Video Processing | Hardware Video Acceleration |
| AI Computing | CPU DL Boost، GPU Compute |
| Data Processing | SIMD، Parallel Processing |
| Virtualization | Intel VT-x، VT-d |
| Software Development | Rust، C++، C#، Python |
| Linux Development | WSL2 |
| Storage Processing | NVMe، PCIe |
| Automation | PowerShell، Python |

---

## 11. ملخص الأرقام

| البند | القيمة |
|---|---|
| GPU Compute Units | 40 |
| GPU Stream Processors | 2,560 |
| GPU FP32 Peak | 9.86 TFLOPS (نظري) |
| GPU Memory Bandwidth | 448 GB/s |
| VRAM | 8GB GDDR6 |
| CPU Cores / Threads | 6 / 12 |
| CPU L3 Cache | 18MB |
| System RAM | 16GB DDR4 |
| RAM Bandwidth | 51.2 GB/s (نظري) |
| PCIe GPU Interface | 4.0 x16 |
| NVMe Interface | PCIe 3.0 x4 |

---

## 12. علاقة الجهاز بمشروع LumeGX-RDNA1

### ميزات D3D12 التي يتعامل معها المشروع على هذا الكارت

| الميزة | على RX 5700 XT | ما يفعله المشروع |
|---|---|---|
| Mesh Shaders | غير موجودة (Tier 0) | Mesh records: compute ثم vertex shader خاص بالمشروع |
| Barycentrics | غير موجودة | مرحلة Geometry Shader |
| Ray Tracing (DXR 1.1) | غير موجود | الأشعة لا تصيب شيئًا، مع ambient fill |
| Shader Model 6.6+ / Resource Binding Tier 3 | موجود | أساس الشيدرز المترجمة (`ResourceDescriptorHeap[]`) |
| Wave32 / Wave64 | موجود | الشيدرز التي تعتمد على شكل الـ wave تعلن حجم الـ wave الخاص بالكونسول |
| Resizable BAR | يحتاج تفعيلًا من الـ BIOS والـ Registry | كتابة الـ heap الرسومي للعبة مباشرة في ذاكرة الكارت (`LARP_FED_MAPPED`) |

### الفرق عن جهاز الاختبار في README المشروع

README المشروع يقيس الأداء على **i3-10105 (4 أنوية / 8 مسارات)**. جهازك **i5-12400F (6 أنوية / 12 مسارًا)**، وأنويته من معمارية أحدث وأسرع في كل نواة.
- عنق الزجاجة المذكور في README هو المعالج: 140 إلى 160 ms في كل إطار لتسجيل الأوامر، ومعظمها في ربط الموارد (binds). لذلك يُتوقع أن يتحسن هذا الجزء تحديدًا على جهازك.
- **عمّال DirectStorage:** الـ launcher يطلب 4 عمّال فقط على الأجهزة التي فيها 5 إلى 8 مسارات. جهازك فيه 12، فيأخذ عاملًا لكل مسار. يمكن تجربة القيمتين بالمفتاح `LARP_DSTORAGE_WORKERS`.
- **عمّال الـ Pipelines:** `play-rx5700xt.cmd` يضع `LARP_PIPELINE_BACKGROUND_THREADS=2` لأن جهاز الاختبار رباعي الأنوية. مع 6 أنوية يمكن تجربة 3 أو 4.
- **ربط الموارد على أكثر من thread** (`LARP_HEAP_PASS_THREADS`) كان أبطأ على جهاز الاختبار رباعي الأنوية. يستحق إعادة القياس على 6 أنوية.
- **ذاكرة RAM 16GB:** نفس جهاز الاختبار، فميزانية البث الافتراضية (2500 MB) مناسبة.

### التقنيات القابلة للاستغلال في المشروع

1. **AVX2:** فك الضغط وتحويل البيانات. `zlib-rs` يستخدمه بالفعل.
2. **Multithreading:** عمّال الـ Pipelines، وDirectStorage، وthreads تسجيل الأوامر.
3. **GPU Compute:** تشغيل mesh programs كـ compute، والـ culling والحسابات.
4. **Asynchronous Compute:** الطبقة تشغّل طوابير compute الأربعة الخاصة باللعبة على طابور compute واحد في الجهاز.
5. **Indirect Rendering:** دفعات `ExecuteIndirect` لـ mesh records تقلل تدخل المعالج.
6. **عرض نطاق GDDR6:** نقل البيانات ومعالجتها.
7. **PCIe 4.0 x16 مع Resizable BAR:** كتابة مباشرة في ذاكرة الكارت.
8. **NVMe:** تحميل الأصول وكاش الشيدرز والـ Pipelines.
9. **Dual Channel:** عرض نطاق الذاكرة للمعالج.

---

## 13. معلومات ناقصة لإكمال الملف

- **موديل الرامات والشركة المصنّعة:** لمعرفة الـ Timings والـ CAS Latency والـ SPD.
- **موديل الـ NVMe:** لمعرفة المتحكم ونوع الـ NAND والـ DRAM Cache والسرعات.
- **موديل مزود الطاقة:** لمعرفة توزيع الطاقة والموصلات والحمايات والشهادة.
- **موديل مشتت المعالج:** لمعرفة عدد الـ Heat Pipes والمروحة ومواصفات التبريد.

## المراجع الرسمية

- [Sapphire PULSE RX 5700 XT](https://www.sapphiretech.com/en/consumer/pulse-radeon-rx-5700-xt-8g-gddr6)
- [Intel Core i5-12400F](https://www.intel.com/content/www/us/en/products/sku/134587/intel-core-i512400f-processor-18m-cache-up-to-4-40-ghz/specifications.html)
- [MSI PRO H610M-E DDR4](https://www.msi.com/Motherboard/PRO-H610M-E-DDR4/Specification)
