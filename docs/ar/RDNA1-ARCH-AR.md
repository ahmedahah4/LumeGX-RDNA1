# معمارية AMD RDNA1 (RX 5700 XT): مراجعة وربط بمشروع LumeGX

ملخص منقّح للنص الملصوق، بعد التحقق من دقته، مع قسم يربط كل خاصية بكود LumeGX.

---

## 1. ملاحظات على دقة النص

| النقطة | الحكم |
|---|---|
| 40 CU، 2560 SP، 160 TMU، 64 ROP، 8GB GDDR6 بعرض 256-bit و448 GB/s، 10.3 مليار ترانزستور | ✅ صحيح |
| Game 1755 MHz، Boost 1905 MHz، 9.75 TFLOPS، 225W | ✅ صحيح، لكنها أرقام **النسخة المرجعية (Reference)**. كارتك **Sapphire Pulse** أعلى قليلًا: 1815 / 1925 MHz وحوالي 9.86 TFLOPS (انظر `HARDWARE-AR.md`). الأرقام ليست متعارضة، فكل مجموعة تخص موديلًا مختلفًا |
| WGP = وحدتا CU، وكل CU فيها SIMD32 ×2، وWave64 يُنفَّذ على نصفين | ✅ صحيح |
| LDS = 128KB لكل WGP، و64 bank | ✅ صحيح. لكن **D3D12 يحدّ `groupshared` بـ 32 KB لكل thread group**، فالـ 128KB لا يصل إليها الـ shader كاملة |
| GDS | ⚠️ موجودة في العتاد، لكن **لا يمكن الوصول إليها من D3D12 أو HLSL**، فلا فائدة عملية منها للمشروع |
| `DS_PERMUTE` و`DS_BPERMUTE` على 32 lane | ✅ حسب دليل الـ ISA، تبادل الـ lanes يتم على 32 lane في المرة الواحدة |
| Workgroup حتى 1024 thread | ✅ صحيح، وهو أيضًا حد D3D12 |
| "Shader Model 6 حسب التعريف" | ✅ ومع تعريف حديث وAgility SDK: **SM 6.8** وResource Binding **Tier 3** (من README المشروع) |
| قائمة ما ليس في العتاد: Mesh وTask وRT وMatrix وInfinity Cache وVRS وSampler Feedback وAV1 | ✅ صحيحة |
| **نقطة ناقصة ومهمة** | GPU الكونسول (Xbox Series) هو **RDNA2 (GFX10.3)**، وكارتك **RDNA1 (GFX10.1)**. المشروع لا يشغّل كود الكونسول على الكارت مباشرة: يترجمه إلى DXIL، ثم يترجمه تعريف AMD من جديد لـ RDNA1. لذلك فروق الـ ISA بين الجيلين (مثل `image_bvh_intersect_ray` الخاصة بـ RT) يعالجها المترجم |

---

## 2. المواصفات (الملخص)

| | النسخة المرجعية | Sapphire Pulse (كارتك) |
|---|---|---|
| Game / Boost | 1755 / 1905 MHz | 1815 / 1925 MHz |
| FP32 / FP16 | 9.75 / 19.51 TFLOPS | حوالي 9.86 / 19.71 TFLOPS |
| الباقي | 40 CU، 80 SIMD32، 2560 SP، 160 TMU، 64 ROP، 8GB GDDR6، 448 GB/s، PCIe 4.0 | نفسه |

**وحدات التنفيذ:**
- VALU: العمليات المتجهة. SALU: العمليات العددية المشتركة.
- VGPR: سجلات لكل thread. SGPR: سجلات مشتركة للـ wave.
- EXEC: قناع الـ threads النشطة.
- Wave32 أو Wave64.
- الفكرة المهمة: **الفصل بين العمل العددي (scalar) والمتجه (vector)**. ما هو مشترك بين كل threads الـ wave يُحسب مرة واحدة.

**الذاكرة:** VGPR/SGPR، ثم LDS (128KB لكل WGP)، ثم Scalar وVector Cache، ثم L1 المشترك، ثم L2، ثم GDDR6.

**الحسابات:** FP32، FP16 (منها packed: `V_PK_FMAC_F16`)، INT32، INT16، FMA، عمليات البتات (popcount، leading zeros)، min/max، المقلوب، الجذر، الدوال المثلثية، التحويلات.

**الرسم:** المراحل التقليدية كاملة: IA، VS، HS/DS (tessellation)، GS، Rasterizer، PS، Depth/Stencil، مع Instancing وIndexed وIndirect وMSAA وEarly-Z.

**غير موجود في العتاد:** Mesh/Task Shaders، Ray Tracing، مسرّعات المصفوفات، Infinity Cache، VRS، Sampler Feedback، فك ترميز AV1.

---

## 3. ما يعنيه كل هذا لمشروع LumeGX (من الكود)

| خاصية RDNA1 | كيف يتعامل معها LumeGX | المكان في الكود |
|---|---|---|
| **لا Mesh Shaders** | **Mesh records**: برنامج الـ mesh يُترجم إلى compute يكتب سجلات، ثم `DrawInstanced` بـ vertex shader خاص بالمشروع | `larp-shader/src/emit/mesh_records.rs`، `larp-gpu/src/meshrecords.rs` |
| **لا Ray Tracing** | الأشعة لا تصيب شيئًا (empty walks)، وambient fill يُحسب على الكارت، وسقف لتعريض الصورة (exposure) | `emit/sites.rs`، `ambient.rs`، `exposure.rs` |
| **لا Barycentrics** | مرحلة Geometry Shader، وهي **موجودة في عتاد RDNA1** | `emit/bary.rs` |
| **Wave32/Wave64** | المشروع يختار أعرض wave يدعمها الكارت (`WaveLaneCountMax`)، فبرامج wave64 الخاصة بالكونسول تعمل wave64 على RDNA1. على الكروت التي تدعم 32 فقط (NVIDIA) يدمج المشروع كل lane-ين من الكونسول في thread واحد (lane pairs) | `larp-gpu/src/host.rs:1926-1942`، `emit/bitcode/pairs.rs` |
| **Scalar مقابل Vector** | هذا أصل إصلاح **تعليق الـ GPU** (`DEVICE_HUNG`) على كارتك: فهارس الـ descriptors غير الموحدة في الـ pixel shaders تُقرأ كقيمة واحدة للـ wave (`LARP_PS_NONUNIFORM_FIRST_LANE`)، بدل حلقات "waterfall" التي يولّدها تعريف AMD وكانت تعلّق الكارت | `docs/rx5700xt-records-hang.md` |
| **تحديد الجيل من معرّف PCI** | `0x7310..=0x737F` = RDNA1، و`0x731F` = RX 5700 XT | `larp-gpu/src/amdgen.rs` |
| **FP16 packed** | المترجم ينقل عمليات half الخاصة بالكونسول كما هي | `emit/halves.rs`، `lower.rs` |
| **LDS** | الـ `groupshared` الخاص بالكونسول يُترجم كما هو، وهو محدود بـ 32 KB في D3D12 | `emit/lower.rs` |
| **Indirect Dispatch/Draw** | دفعات `ExecuteIndirect` لـ mesh records، والـ GPU يحسب الوسائط بنفسه في مرحلة clamp | `draw.rs` `flush_mesh`، `indirect.rs` |
| **8GB VRAM** | يعمل كـ Series S، بميزانية بث 2500 MB، وbuffer الـ records بحجم 128 MB | `play-rx5700xt.cmd`، `cardmem.rs` |
| **PCIe 4.0 مع Resizable BAR** | كتابة الـ heap الرسومي للعبة مباشرة في ذاكرة الكارت (`LARP_FED_MAPPED`). هذا أعطى نصف وقت المعالج في play23 | `heapfeed.rs` |

---

## 4. أشياء من النص يمكن استغلالها فعليًا

1. **أدوات AMD (من القسم 12 في النص).** هذه أهم نقطة عملية:
   - **Radeon GPU Profiler (RGP)**: يعرض ما يحدث داخل الكارت لكل pass: الـ occupancy، والـ barriers، وزمن كل wave. أدق بكثير من `LARP_CARD_TIMES` لدراسة mesh records والـ barriers على RDNA1.
   - **Radeon GPU Analyzer (RGA)**: يأخذ DXIL الذي يولّده المترجم ويعرض كود RDNA1 الناتج وعدد الـ VGPR/SGPR. هكذا يمكن معرفة سبب انخفاض الـ occupancy في برامج mesh records، أو رؤية حلقات waterfall قبل أن تعلّق الكارت.
   - **Radeon Memory Visualizer (RMV)**: يحلل استخدام الـ 8GB، وهذا مفيد لضبط ميزانية البث.
2. **Wave64 على RDNA1 يكلف دورتين لكل تعليمة VALU.** برامج الكونسول wave64، ولا يمكن تغيير ذلك دون تغيير المعنى. لكن برامج الـ **compute** المكتوبة من المشروع نفسه (مثل مرحلة clamp وحساب الـ ambient fill) يمكن أن تُعلن `WaveSize(32)` إن لم تستخدم عمليات تعتمد على الـ wave. هذه الخاصية في SM 6.6 للـ compute فقط، أما الـ vertex والـ geometry shaders فيختار التعريف حجم الـ wave لها. **الفائدة غير مضمونة، فيجب قياسها بـ RGP.**
3. **حد 32 KB لـ `groupshared`.** إذا ظهرت برامج كونسول تحتاج أكثر، فهذا سبب فشل ترجمتها على أي كارت، وليس على RDNA1 وحده.

---

## 5. المراجع الأصلية

1. [AMD RDNA Architecture Whitepaper](https://www.amd.com/system/files/documents/rdna-whitepaper.pdf)
2. [RDNA 1.0 ISA Reference Guide](https://www.amd.com/content/dam/amd/en/documents/radeon-tech-docs/instruction-set-architectures/rdna-shader-instruction-set-architecture.pdf)
3. [Optimizing for the Radeon RDNA Architecture (GPUOpen)](https://gpuopen.com/wp-content/uploads/slides/GPUOpen_Let%E2%80%99sBuild2020_Optimizing%20for%20the%20Radeon%20RDNA%20Architecture.pdf)
4. [AMD GPUOpen: RDNA](https://gpuopen.com/rdna/)، وفيه أدوات RGP وRGA وRMV
