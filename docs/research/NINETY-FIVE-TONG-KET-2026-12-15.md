# Ninety-Five: tổng kết dogfood SOS Kit 0.6.1

Ngày 15/12/2026. Nối tiếp bản phân lớp 17/11 (chỉ có trên máy). Nguồn: repo `tradejournal` tại `8660ccf` (`docs/HARNESS-EXP.md`, `docs/LOI-DIEU-PHOI.md`, `docs/CHU-NHA-FEEDBACK.md`, `evidence/ready/runs.log`), `sos score`, `sos usage`. Kit trong app: `65044dc353ba`, không đổi từ 13/11.

## App đang ở đâu

- 1.0 (1) nộp App Review 8/12, còn chờ Apple theo sổ của app ngày 11/12. 1.1 (2) qua gate ready 11/12, chờ 1.0 được duyệt.
- `FEATURES.json`: 14/16 đạt; J11-B và J12 còn `false`. Bảng `[stage]` vẫn ghi H dù app đã nộp Store.

## Số đo

| Đo | Kết quả |
|---|---|
| Commit | 567, từ 12/11 tới 15/12 |
| Token Claude, quy theo giá niêm yết để so (không phải hoá đơn) | ≈ 1.800 $: tới 16/11 ≈ 458 $ (25%), 17/11–07/12 ≈ 1.155 $ (64%), từ 08/12 ≈ 188 $ (10%) |
| Vai Thợ chạy Opus 5.5 | 63% token |
| `sos gate ready` | 45 lượt: 21 xanh, 24 đỏ (5 đỏ ngay ở giây 0); tổng 67,8 giờ máy, 38,7 giờ là lượt đỏ |
| Một lượt gate | 3 phút (12/11) → 3,3 giờ (11/12) |
| Người soát Codex qua `sos role` | 160 lượt, 0 lượt hỏng; khoảng 55 lượt cho riêng J11 lát A |
| Advisor | 33 lượt, 2 hỏng |
| Sổ lỗi theo `sos score` | 126 commit fix: reviewer 95, gate 12, test 12, advisor 4, owner 3 |
| Sổ lỗi đếm mọi commit có `Caught-by:` | 250: reviewer 208, test 17, gate 13, owner 5, advisor 5, bite 2 |

Cách đọc hai dòng cuối: `sos score` chỉ đếm commit có tiêu đề fix. 124 commit còn lại có ghi sổ nhưng không phải commit fix (110 là `test:`). `escape_rate` 2% không dùng được: sáu góp ý UX của Chủ nhà ngày 13/11 nằm trong commit gộp `385ca14` (462 file), không có trailer.

## Kết luận (viết lại chiều 15/12, sau khi đọc các session và lời Chủ nhà)

Bản đầu của file này ghi «người soát khác họ model là phần đáng tiền nhất» và xếp quản máy iOS lên đầu. Cả hai đều lệch: bản đó đếm số lỗi bắt được mà không hỏi lỗi nằm ở app hay ở chính bộ kiểm.

Chủ nhà nhận xét 15/12: kit mới tệ về điều phối, tệ về thời gian, không nhanh hơn. Số liệu ủng hộ nhận xét đó.

### 1. Vòng soát bộ kiểm VoiceOver, 26/11–03/12

Khối «Recorded results» (J11 lát A) viết xong code ngày 25/11. Tám ngày sau đó đi vào việc làm chặt bài kiểm trợ năng.

| Đo | Kết quả |
|---|---|
| Lượt Thợ / lượt Codex | tới lượt 73 / tới lượt 55 |
| Dòng đổi 26/11–05/12 | bộ kiểm trợ năng 11.388, code app 548 |
| `A11yAuditUITests.swift` | 811 dòng (25/11) → 8.307 (03/12); cả app 22.154 dòng |
| Lỗi Người soát bắt, 26/11–03/12 | 91 commit, 73 không đụng code app |
| Giữ simulator | 53 giờ trong 8 ngày (gồm một lượt gate ngày 03/12) |
| Token Claude | ≈ 388 $ quy đổi, 22% cả dự án |

- Vòng này có tìm ra lỗi thật ở cỡ chữ lớn: chữ tràn nút Buy/Sell, hàng bị mờ dưới thanh trên, công tắc khó đọc. Bản sửa giao diện cuối cùng là `fe94430`, 30/11, Codex lượt 21. Từ lượt 22 tới 55, thay đổi duy nhất trong app là thêm id cho tab.
- Hub kết luận ngày 03/12: từ lượt 43 tới 55, mọi lỗi chặn đều là ca dựng ra, chưa thấy trong log thật. Fable chỉ ra bài này không thể xanh từ lượt 48, vì năm màn chưa có bảng kê.
- Quản đốc biết từ 01/12 14:30 («37 lượt chỉ để làm bài kiểm này cho chặt… chứ không phải app có lỗi trợ năng») nhưng vẫn chạy tiếp tới lượt 73.
- Vòng chỉ dừng khi Chủ nhà ra lệnh ngày 03/12 và đưa cách làm: lập trọn bộ giả định trước, rồi soát một lần. Danh sách đóng có sau 15 phút. Sau đó 10 bài trợ năng được miễn khỏi gate, Chủ nhà nghe VoiceOver trên iPhone ngày 07/12 và cho qua.
- `LOI-DIEU-PHOI.md` và `HARNESS-EXP.md` của app không ghi vụ này. Đây là lỗi điều phối đắt nhất dự án.

### 2. Mọi thứ khoá vào test tổng, 03/12–07/12

| Lượt | Giờ chạy | Kết quả |
|---|---|---|
| 03/12 16:17 | 4,6 | Đỏ. Một lỗi app thật: nút `Log a trade` bị đẩy xuống dưới mép màn |
| 04/12 14:16 | 4,7 | Đỏ. Bài kiểm không tìm thấy tab, do chính lượt 72 đổi cách tìm tab sang id |
| 05/12 07:44 | 4,3 | Đỏ. Ổ đầy |
| 05/12 12:16 | 4,4 | Đỏ. Bài J9 chập chờn |
| 05/12 17:17 | 2,2 | Xanh, sau khi tách bộ trợ năng và cho chạy lại bài đỏ |
| 07/12 17:09 | 6,7 | Xanh, bản đầy đủ trước khi nộp |

- Bốn lượt đỏ tốn 18 giờ, ra một lỗi app thật. Lỗi đó có từ 25/11, lọt 8 ngày vì từ 23/11 tới 03/12 không có lượt tổng nào chạy trọn.
- 10 bài đã biết chắc đỏ vẫn được chạy mỗi lượt: 125 trong 251 phút.
- Luật «xanh mới cài iPhone» bị hiểu thành phải xanh cả lượt tổng, nên lỗi nhỏ nào cũng kéo theo 4–5 giờ.
- Cách gỡ cũng từ Chủ nhà: 05/12 hỏi giải pháp, 07/12 bảo lát nhỏ test riêng, 08/12 chặn một lượt chạy cả bộ unit, 09/12 bảo bỏ VoiceOver khỏi lượt tổng.

### 3. Chủ nhà phải trực thay Quản đốc

- Hộp crash do test hiện trên máy Chủ nhà: 13/11, 14/11, 16/11, 18/11, 09/12. Lần 09/12 giống lần 14/11. Bài học đã ghi nhưng không chặn được lặp lại.
- Ổ đầy: 27/11, 30/11, 04/12, 07/12, 09/12. Phần lớn do Chủ nhà thấy trước.
- Khoảng 15 lần Chủ nhà phải hỏi làm tới đâu, ai giữ simulator, còn bao lâu.
- Nhập tay hơn 100 lệnh, form quá nhiều ô: không vai nào thấy trước Chủ nhà.

### 4. Nhanh hay chậm

| App | Từ commit đầu tới TestFlight |
|---|---|
| Payquill (kit đời cũ) | 8 ngày (22/09–30/09) |
| App nhà (v3) | 9 ngày (25/10–03/11) |
| Ninety-Five (0.6.1) | 26 ngày (12/11–08/12) |

Ba app khác phạm vi, nên không suy ra kit chậm gấp ba. Nhưng không có số nào cho thấy kit mới nhanh hơn. 12 tính năng đầu đạt sau 5 ngày; phần chậm nằm ở đoạn soát và kiểm phía sau.

## Kit góp phần ở đâu

- **Không có luật dừng.** `CONTRACT.md` chỉ bảo dừng khi lặp mà không có bằng chứng mới. Codex lượt nào cũng có phản ví dụ mới, nên luật này không bao giờ kích hoạt.
- **Không phân biệt lỗi app với lỗi bộ kiểm.** `reviewer.md` coi mỗi đột biến sống sót là một finding; `CONTRACT.md` giữ trạng thái chưa sẵn sàng khi còn finding chặn. Gộp lại, một kẽ hở của bài test chặn app như lỗi thật.
- **Có luật đẩy vòng lặp đi tiếp.** `orchestrator.md`: sửa hỏng hai lần thì gọi Người soát. Nó gọi thêm soát đúng lúc cần dừng lại để xem lại cách làm.
- **`sos gate ready` là một khối.** Không có tầng, không chạy lại riêng bài đỏ, không đo ổ, không có trần thời gian. `VERIFY.md` có ghi đừng chạy cả bộ mỗi lượt, nhưng không gì giữ điều đó.
- **`sos score` khen nhầm.** Nó đếm 95 lỗi cho Người soát mà không cho biết bao nhiêu lỗi nằm ở bộ kiểm.

Phần của Quản đốc trong repo: hiểu «xanh mới cài iPhone» thành phải xanh cả lượt tổng, và theo đuổi bộ kiểm trợ năng tới cùng.

## Đính chính và lỗi mới xác nhận

- **`sos role` đọc `.sos.toml` bản đã `git add`, không đọc bản đang sửa.** App ghi (17/11) là lệnh bỏ qua `model` của riêng `[roles.worker]`. Dựng lại 15/12 trên repo tạm: Thợ và Kiến trúc sư đều trả model cũ khi chưa stage; với Thợ, `git add` xong thì đúng. Cùng loại với lỗi đã sửa cho `sos check` ở `35e60d6`.
- `HARNESS-EXP.md` §9 còn ghi «mở» nhưng đã sửa ở `35e60d6`.

## Ba bên đối chiếu (15/12)

Codex và Hub nhận cùng một [hồ sơ](NINETY-FIVE-HOI-Y-KIEN-2026-12-15.md) không kèm kết luận của file này. Bản gốc: `evidence/roles/20261215-ninetyfive-y-kien-codex.md` (chỉ có trên máy) và `PROJECT-RESEARCH/NINETY-FIVE-VI-SAO-CHAM-2026-12-15/KET-LUAN.md` trong repo Hub.

**Cả ba cùng kết luận:**
- Nguyên nhân 1 là vòng soát chính bộ kiểm không có điểm dừng; nguyên nhân 2 là lượt tổng quá nặng và chặn cả việc cài máy. Thứ tự giữa hai cái là suy luận, chưa có giờ công của Thợ.
- Kit thiếu luật dừng: mỗi phản ví dụ mới được tính là bằng chứng mới. Kit không bắt chạy lượt tổng sau mỗi lần sửa; `VERIFY.md:11` dặn ngược lại. Phần áp dụng sai là của Quản đốc.
- App khó hơn thật, nhưng độ khó đó không giải thích được đoạn 30/11–03/12.
- Người soát có ích khi soát app, hết ích khi soát bộ kiểm. Không đủ dữ liệu để nói kit 0.6 luôn chậm hơn.

**Hub đo thêm:** từ bản sửa giao diện cuối (30/11 15:41) tới 03/12 có 54 commit, khoảng 7.300 dòng bộ kiểm, 6 dòng app. Ninety-Five có 235 bài giao diện, năm app trước có 0–25; ở lượt 11/12 phần này chiếm 186 trong 200 phút. Lượt rút gọn đã tăng từ 2,2 giờ (05/12) lên 3,2–3,4 giờ (10–11/12).

**Điểm lệch:**

| Điểm | Codex | Hub | Đề xuất |
|---|---|---|---|
| Dừng vòng soát | Sau hai vòng cùng họ lỗi, Quản đốc phải chọn | Tối đa hai lượt soát lại; 24 giờ app không đổi thì dừng | Hai lượt soát lại, rồi Quản đốc chọn. Cầu dao 24 giờ để sau |
| Lỗi «chưa thấy trong log» | Không đủ để bỏ ca mất dữ liệu | Không được chặn nếu là lỗi bộ kiểm | Chỉ áp cho lỗi bộ kiểm. Mất dữ liệu, tiền, riêng tư trong app vẫn chặn |
| Lượt tổng | Chạy trước bản ứng viên | Trần 45 phút, chạy đủ một lần trước khi nộp | Có trần. Lấy 45 phút làm mức thử, chỉnh theo app |
| Nguyên nhân 3 | Môi trường làm nhiễu bằng chứng | Vạch đích 1.0 dời sau 17/11 | Cả hai có thật, nhẹ hơn hai cái đầu |

**Về luật «xanh mới cài iPhone».** Hub coi việc Chủ nhà giữ luật này ngày 03/12 là một phần nguyên nhân. Chủ nhà đính chính 15/12: ý của luật là như các app trước, test code xanh, không lỗi, thử giao diện trên simulator xong thì cài, vì Chủ nhà không dùng bản lỗi. Ý đó đúng và giữ nguyên. Chỗ sai là kit và Quản đốc hiểu «xanh» thành lượt tổng 4–7 giờ có cả bài đã biết chắc đỏ. Chủ nhà cũng là người thấy lâu bất thường, lật lại và ngắt vòng.

## Thứ tự sửa kit đề xuất

Chủ nhà 15/12: bàn trước rồi mới sửa. Mục 1 và 2 đã làm thử cùng ngày, [thiết kế và kết quả](../plans/DUNG-VONG-SOAT-2026-12-15.md); các mục còn lại chưa làm.

| # | Việc | Xong khi |
|---|---|---|
| 1 | Luật dừng vòng soát. Chỉ chặn khi là lỗi người dùng gặp, hoặc log chạy thật cho thấy bài kiểm báo sạch sai. Lỗi của bộ kiểm sửa một lượt, còn lại ghi vào giới hạn đã biết. Trước khi soát phải có danh sách giả định đóng (cách của Chủ nhà 03/12) | Dựng lại J11A: tới lượt soát thứ ba mà diff không đụng code app thì `sos role reviewer` dừng và đòi Quản đốc quyết |
| 2 | Test theo tầng: lát nhỏ chạy bài liên quan; tổng chỉ chạy cho bản sẽ nộp; bài đỏ chạy lại riêng; bài đã biết đỏ không chạy; có trần thời gian | Sửa một lỗi nhỏ không kéo theo lượt tổng |
| 3 | Quản máy iOS: hàng đợi simulator, khoá tự gỡ, đo ổ, dừng ngay khi test crash lần đầu | Chủ nhà không còn là người báo ổ đầy và hộp crash |
| 4 | Bản vẽ: dữ liệu người dùng vào app bằng đường nào, mấy thao tác; hành trình phải có trong `FEATURES.json` | Ca «100 lệnh» lộ ra trước khi dựng form |
| 5 | `sos score` tách lỗi app với lỗi bộ kiểm, đếm được lỗi Chủ nhà báo; `sos role` đọc bản đang sửa | Đoạn 26/11–03/12 hiện ra là phần lớn không đụng app |

NF-H1 (siết cách đóng finding) phải làm sau mục 1. Làm trước thì nó kéo dài thêm vòng lặp.

Giới hạn: giờ giữ simulator lấy từ `~/.cache/ninetyfive/sim-turn.log`, chỉ có từ 23/11. Token không gồm Codex.
