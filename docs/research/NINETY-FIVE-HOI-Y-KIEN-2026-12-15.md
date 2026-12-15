# Hỏi ý kiến độc lập: vì sao Ninety-Five chậm

Reviewing: quy trình làm việc (cách SOS Kit điều phối AI làm app), không phải code của app.
Goals: Chủ nhà làm solo, muốn giữ hai đầu (ý đồ và nghiệm thu), AI lo phần giữa; app phải đúng, bền và ra nhanh. Gốc: `docs/PHILOSOPHY.md`, `harness-lite/CONTRACT.md`.

Hồ sơ này chỉ có lời Chủ nhà, số đo và nguồn. Quản đốc đã có kết luận riêng và cố ý không ghi ở đây. **Đừng mở** `docs/research/NINETY-FIVE-TONG-KET-2026-12-15.md` hay `docs/research/NINETY-FIVE-DOGFOOD-2026-11-17.md`, và đừng đọc `docs/BACKLOG.md` của sos-kit, trước khi viết xong chẩn đoán của mình.

## Lời Chủ nhà (15/12/2026)

- «có 1 tuần chỉ chạy test, xong codex mỗi lần lại tìm ra 1 lỗi, rồi chạy full test, chạy full test thì 6 tiếng nhưng 1 lỗi thì lại kiểu nhỏ nhỏ, rồi thì ko biết khóa lỗi để nó lỗi vòng lặp»
- «test thì bị khóa vào full test nên tốn thời gian quá, xong còn voiceover, cứ bị đỏ hoài»
- «bản kit mới vừa tệ về mặt điều phối, vừa tệ về mặt thời gian, hoàn toàn ko nhanh hơn tí gì»
- «đợt ninetyfive là anh làm hơi bị nhiều, mấy app kia anh còn làm ít hơn đấy, thế mà chậm hơn, tính năng cũng ko nhiều hơn»

## Số đo so với các app iOS trước

Mốc cuối là lần lên TestFlight hoặc chuẩn bị nộp đầu tiên thấy trong git. Đây là các app khác nhau, không có đối chứng.

| App | Git, từ → mốc | Commit | Tin nhắn của Chủ nhà | Ngày có nhắn | Giờ phiên hoạt động | Dòng app | Dòng test | Trong đó test trợ năng |
|---|---|---|---|---|---|---|---|---|
| App nhà | 25/10 → 03/11 | 140 | không đủ dữ liệu | – | 15 | 21.481 | 13.835 | 0 |
| Payquill (`tally`) | 22/09 → 30/09 | 253 | 31 | 7 | 44 | 16.470 | 20.359 | 253 |
| TurnSigil | 09/10 → 05/11 | 161 | 71 | 11 | 30 | 14.603 | 16.481 | 324 |
| Thirty | 02/09 → 17/09 | 170 | 54 | 6 | 22 | 16.777 | 21.565 | 152 |
| Lucilius | 01/09 → 07/09 | 173 | 32 | 2 | 5 | 10.569 | 7.347 | 0 |
| Ninety-Five (`tradejournal`) | 12/11 → 08/12 | 521 | 264 | 26 | 120 | 24.789 | 43.781 | 9.008 |

Cách đo và chỗ yếu: giờ phiên là tổng các khoảng cách dưới 30 phút giữa hai sự kiện trong transcript Claude, nên không tính lúc chờ test dài và thiếu phần nào nằm ở phiên khác. Git của Lucilius và Thirty bắt đầu khi app đã dựng được một phần. Dòng code đếm ở bản hiện tại, không phải ở mốc. Transcript app nhà nằm phần lớn ở phiên khác.

| Cơ chế kit | Năm app trước | Ninety-Five |
|---|---|---|
| `[ready] cmd` (test tổng qua `sos gate ready`) | để trống | `scripts/ready.sh`, 45 lượt: 21 xanh, 24 đỏ |
| Lượt `sos role reviewer` có ghi sổ | app nhà 32, bốn app còn lại 0 (có thể soát bằng cách khác: tiêu đề commit nhắc review từ 29 tới 53 lần mỗi app) | 160 |
| Kit lúc làm | đời cũ tới 0.4 | 0.6.0–0.6.1: thêm bản vẽ, bộ xương, sổ lỗi `Caught-by`, chặng A→K |

## Số đo trong Ninety-Five

- 12 tính năng ghi đạt ngày 17/11. Nộp App Store 08/12.
- Một lượt test tổng: 3 phút (12/11), 2 giờ (21/11), 4,6 giờ (03/12), 6,7 giờ (07/12, bản đầy đủ). Danh sách: `evidence/ready/runs.log` của app.
- 26/11–03/12: 91 commit ghi `Caught-by: reviewer`, trong đó 73 không đổi file nào của app. Đánh số lượt trong sổ: Thợ tới 73, Codex tới 55, cùng một lát J11-A.
- 26/11–05/12: bộ kiểm trợ năng đổi 11.388 dòng, code app 548 dòng.
- 12/11–25/11: 90 commit ghi `Caught-by: reviewer`, trong đó 67 có đổi code app.
- Bốn lượt tổng đỏ 03/12–05/12 dài 4,3–4,7 giờ mỗi lượt. Nguyên nhân ghi trong `docs/BACKLOG-ARCHIVE.md` và `docs/QUYET-DINH.md` mục 3/12–5/12.

## Nguồn để tự kiểm

- App: `~/code/tradejournal`: `git log`, `docs/LOI-DIEU-PHOI.md`, `docs/HARNESS-EXP.md`, `docs/CHU-NHA-FEEDBACK.md`, `docs/QUYET-DINH.md` (mục 3/12–7/12), `evidence/roles/` (báo cáo soát `*J11A-code-*-codex.md`), `docs/research/hub-a11y-gia-dinh-2026-12-03/KET-LUAN.md`.
- Kit: `~/sos-kit/harness-lite/` (`CONTRACT.md`, `VERIFY.md`, `roles/*.md`).
- App khác: `~/code/{tally,turnsigil,thirty,lucilius,home-control}`.

Chỉ đọc. Không sửa file nào ở các repo trên, không chạy test, build hay simulator.

## Câu hỏi

1. **Vấn đề gốc là gì?** Nêu tối đa ba nguyên nhân, xếp theo mức đóng góp vào thời gian mất. Mỗi nguyên nhân kèm bằng chứng tự kiểm được và điều gì sẽ bác bỏ nó.
2. **Phần nào do kit, phần nào do cách Quản đốc làm, phần nào do bản thân app khó hơn?** Dẫn đúng dòng luật của kit nếu luật đó gây ra hoặc không chặn được.
3. **Vai của chính người soát** trong việc chậm: soát thế nào thì có ích, từ lúc nào thì hết ích?
4. **Bỏ gì, giữ gì, thêm gì?** Ưu tiên bỏ. Tối đa năm thay đổi, mỗi cái nói rõ mất gì khi làm và đo thế nào để biết nó có tác dụng.
5. **Chủ nhà đang hiểu sai hoặc bỏ sót điều gì?** Nói thẳng nếu có. Số nào ở trên không đủ để kết luận thì chỉ ra.

Trả lời bằng tiếng Việt, dưới 900 chữ, tách điều đã kiểm với điều suy đoán.
