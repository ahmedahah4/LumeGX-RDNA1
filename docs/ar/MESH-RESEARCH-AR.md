# بحث: الـ mesh shaders على RDNA1 (2026-12-15)

## الوضع عندنا
- 22 fps في الشارع، والكارت مشغول 95% (42.4 ms جرافيكس من 45 ms للفريم).
- الـ mesh records حوالي 19.5 ms للفريم (draws 8.95 + compute 8.76 + clamps 1.75) في حوالي 174 batch، يعني حوالي 112 µs لكل batch.

## اللي اتقاس واستبعدناه
| الفرضية | القياس | النتيجة |
|---|---|---|
| حجم الذاكرة (bandwidth) | `LARP_MESH_PRUNE_REPORT`: حوالي 70 MB كتابة + 70 MB قراءة للفريم، و95–98% منها بيتقرا | أقل من 1 ms على 448 GB/s، **مش هي السبب** |
| حساب الـ vertices | `LARP_MESH_RECORDS_INDEXED` | مفيش مكسب |
| البيكسلات | `noraster` | 25–31% بس |
| عدد الـ calls | `LARP_MESH_BATCH_MERGE` | +1% |
| التداخل بين الـ batches | `LARP_MESH_BATCH_OVERLAP` | مفيش مكسب |
| نوع الـ barrier | إحنا أصلًا بنستخدم enhanced barriers دقيقة (COMPUTE→VERTEX) | — |

يعني التكلفة **latency وتسلسل** (الـ pipeline بيفضى ويتملى في كل batch)، مش شغل حسابي.

## اللي لقيناه أونلاين
- **larpcity/larp #417, #4741, #4742 (Carl-Llewellyn):** نفس فكرة الـ batching عندنا (runs/regions/hoist). على 5700 XT/Linux من 6.8 لـ 10.9 fps. أحسن build على Windows بالهندسة كاملة كان 15–18 fps، **ونسختنا (22) قدّام**.
- **`LARP_MESH_FAST`** (vertex mode / index-only عند Carl): الـ compute بيكتب indices بس والـ VS بيعيد حساب الـ vertex. واحد جرّبه على 5600 XT وكان أبطأ (حوالي 12 fps). ومع قياس الـ bandwidth فوق، مكسبه عندنا محدود.
- **`LARP_COALESCE_SENDS`** (#2581): بيدمج الـ helper lists في `ExecuteCommandLists` واحد. بيستهدف "between lists"، اللي هو عندنا حوالي 1.9 ms، فالسقف حوالي 4%. مكسبه الأوضح كان على Linux.
- **DirectMesh** (lonewolf0622): mesh shaders حقيقية على RDNA1 عن طريق RADV/NGG، بس **Linux + Proton** بس، وما اتجرّبش على 5700 XT.
- **Tellusim:** compute واحد يبني index buffer كبير ويبعته في draw واحد، أسرع من native على AMD.

## ملاحظات
- طابور الـ `COMPUTE` عند الـ layer نوعه DIRECT (`queues.rs`). على AMD ده مش async compute حقيقي، وفي التشغيلة الأخيرة اللعبة ما بعتتش عليه شغل خالص (compute queue 0.00 ms).

## الخطوة الجاية المقترحة
1. تشغيلة قياس بـ `LARP_MESH_STEPS=1`: مين اللي بيقفل كل batch؟ لو أغلبها قفلات نقدر نشيلها، الـ batches تكبر والـ 174 تقل (زي BATCH_STATE و BATCH_DIRECT اللي جابوا +7% و-11%).
