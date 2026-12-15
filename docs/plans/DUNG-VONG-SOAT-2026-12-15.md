# Luật dừng vòng soát và test theo tầng

Reviewing: blueprint (thay đổi kit; bản chốt sau lượt soát một).
Goals: lời Chủ nhà và số đo ở `docs/research/NINETY-FIVE-TONG-KET-2026-12-15.md`; `docs/PHILOSOPHY.md`; luật của repo ở `CLAUDE.md`.

Chủ nhà duyệt làm thử 15/12/2026. Phạm vi: vòng soát phải tự dừng, và sửa nhỏ không kéo theo lượt test tổng. Codex và Hub đã soát bản nháp; cuối file ghi nhận gì, bỏ gì.

## Điều phải giữ

1. Chủ nhà không nhận bản lỗi. «Xanh rồi mới cài iPhone» có nghĩa như các app trước: test code xanh, không lỗi đã biết, đã thử giao diện trên simulator.
2. Lỗi mất dữ liệu, tiền, riêng tư trong app vẫn chặn, dù mới chỉ là phản ví dụ.
3. Máy giữ luật, không dựa vào ai nhớ.
4. App đã cài kit cũ không hỏng khi lên bản mới.

## Phần A. Vòng soát tự dừng

### A1. Máy đếm

Trước mỗi lượt soát, `sos` tính dấu vân tay của code app trong cây làm việc, kể cả phần chưa commit, rồi đếm số lượt soát đã chạy với đúng dấu đó. Code app đổi thì đếm lại từ đầu.

| Lượt trên cùng code app | Máy làm gì |
|---|---|
| 1–3 | Cho chạy |
| 4–9 | Cứ ba lượt đòi một quyết định: `sos review decide "<đổi cách gì, hoặc giới hạn nào còn lại và bộ kiểm không bắt được gì>"` |
| Từ 10 | Đòi lời Chủ nhà: `sos review decide --owner "<lời Chủ nhà>"`, mỗi lời được thêm ba lượt |

- Đếm cả hai đường gọi: `sos role reviewer`, và subagent `reviewer` của Claude Code qua hook mới `pre-agent`.
- Quyết định và lượt soát ghi vào `.advise-state/calls.jsonl`. `sos review` in trạng thái. Banner đầu phiên in khi đã quá ba lượt, kèm số lượt test tổng chưa xanh liền nhau.
- Code app: `.sos.toml` `[review] product`, một regex. Để trống thì lấy mọi file trừ tài liệu, `evidence/`, `harness-lite/`, `scripts/`, file ẩn và test. Test là thư mục `test`, `tests`, `e2e`, `fixtures`, `__tests__`, thư mục có tên kết thúc bằng `Tests`, và file `*.test.*`, `*.spec.*`, `*_test.*`, `test_*`.
- Ninety-Five phải khai `[review] product`, vì `scripts/engine/Sources/` là công thức của app.

### A2. Luật bằng lời

- Finding về app chặn như hiện nay. Finding về test, công cụ kiểm hay thiếu bằng chứng phủ chỉ chặn khi một lỗi app thật, không phải lỗi cài vào, đã lọt qua nó; hoặc khi nó là thứ duy nhất canh dữ liệu đã lưu, tiền, riêng tư, hay con số app kết luận cho người dùng. `reviewer.md` góc Proof dùng cùng danh sách.
- Sửa hỏng hai lần thì không gọi thêm Người soát. Quản đốc chọn: sửa cách khác, bỏ hoặc đổi cách kiểm, hay ghi giới hạn.
- Trước khi soát một công cụ kiểm, viết danh sách đóng các giả định của nó (cách của Chủ nhà 03/12). Lượt soát chỉ trả lời theo danh sách.
- Finding app còn mở không được đổi thành giới hạn chỉ vì hết lượt.

## Phần B. Test theo tầng

| Tầng | Khi nào | Chạy gì |
|---|---|---|
| Liên quan | Mỗi lần sửa; đủ để cài lên máy Chủ nhà | Test của phần vừa sửa, cộng một danh sách cố định rất ngắn cho hành trình chính; xem màn đã đổi trên simulator |
| Thường ngày, `sos gate ready` | Sau khi gộp một lát, và ít nhất một lần mỗi ngày có code app đổi; chạy nền | `[ready] cmd`: build, toàn bộ unit, mỗi hành trình một bài giao diện |
| Đầy đủ, `sos gate ready --full` | Một lần trên bản sẽ nộp; khi đổi cách lưu dữ liệu | `[ready] full_cmd`. Không trần |

**Máy giữ:**
- `[ready] max_minutes`, mẫu app mới để 45; không khai thì không có trần. Quá trần thì chạy nốt, ghi `OVER`, không tính là xanh. Gấp đôi trần thì dừng cả cây tiến trình, ghi FAIL.
- Không xanh từ hai lượt liền nhau thì in số lượt và tổng giờ đã tốn.
- Lượt xanh gần nhất quá một ngày mà code app đã đổi từ đó thì banner nhắc.

**Luật bằng lời:**
- Xanh để cài máy, trên đúng bản sẽ cài: test tầng Liên quan xanh; đã xem màn đổi trên simulator; không còn lỗi app đã biết ở bất kỳ phần nào, trừ lỗi Chủ nhà đã được báo và đồng ý. Lỗi của bộ kiểm có giữ bản lại hay không thì theo luật finding ở A2.
- Chạy lại bài đỏ một lần để phân loại, không để xoá. Đỏ rồi xanh mà chạm dữ liệu đã lưu, tiền hay riêng tư thì vẫn mở cho tới khi biết nguyên nhân. Bài khác chập chờn hai lượt liền cũng vậy.
- Bài đỏ đã phân xử không do app được rời lệnh: tối đa ba bài, mỗi bài có dòng trong sổ việc và ngày hết hạn.
- Bài canh hành trình chính không được chuyển sang `full_cmd` để vừa trần.

## Thử trên lịch sử Ninety-Five

- Vòng J11A 34 lượt (30/11 15:46 → 03/12 09:16): máy chặn lần đầu 30/11 19:51, hỏi Chủ nhà tối 30/11. Chuỗi 7 lượt 28–29/11 cũng bị chặn, 28/11 21:12.
- Báo nhầm khoảng ba tới bốn chuỗi trên 160 lượt, mỗi lần một câu quyết định. Bản thật đếm cả code chưa commit nên có thể ít hơn.
- Lượt đầu quá 45 phút: 15/11, 47 phút. Trước lượt 4,6 giờ 18 ngày.

## Chỗ yếu đã biết

- Đổi một dòng app là đếm lại. 29–30/11 có sáu commit chạm app, bốn cái chủ yếu phục vụ bộ kiểm.
- Không đếm được: subagent gốc của Codex (không có hook), Người soát được nhắn tiếp trong cùng phiên, và lượt ở worktree khác.
- Lời trong `decide` máy không kiểm được; trần chín lượt bù phần này.
- `.sos.toml` có khoá mới thì bản `sos` cũ từ chối đọc. App chỉ thêm khoá sau khi lên bản mới.
- Mới có một vòng lặp lớn để thử số ba và số chín.
- Khi dừng lượt test ở gấp đôi trần, script dọn dẹp sinh tiến trình nền rồi thoát trong khoảng 0,1 giây thì tiến trình đó còn sót. Không giết đoán. Codex nêu ở lượt soát lại thứ hai; hết lượt nên ghi giới hạn thay vì soát tiếp.

## Kết quả làm thử (15/12)

- Nhánh `feat/review-loop-stop`. Test của kit xanh. Codex soát thiết kế một lượt, soát code hai lượt; Hub soát thiết kế một lượt.
- Chạy bản `sos` mới trên bản sao Ninety-Five, 160 lượt soát với code đã commit tại từng thời điểm: 21 lần bị chặn, 11 lần cần lời Chủ nhà. Vòng J11A chiếm 9 lần hỏi, lần đầu 30/11 21:56. Hai lần còn lại, 16–17/11, rơi vào lúc nhiều code app chưa commit.
- Chưa thử trên một app đang làm thật. Đó là phép thử còn thiếu.

## Nhận và bỏ sau lượt soát một

| Góp ý | Xử lý |
|---|---|
| Codex: cho cài khi lỗi đã biết nằm ở phần khác | Nhận |
| Codex: đỏ rồi xanh chưa chứng minh app đúng | Nhận, áp cho dữ liệu, tiền, riêng tư |
| Codex: subagent reviewer của Claude không qua bộ đếm | Nhận, thêm hook `pre-agent` |
| Codex: không bắt chạy toàn bộ unit mỗi lần sửa | Nhận, toàn bộ unit nằm ở tầng Thường ngày. Hub muốn giữ; theo lời Chủ nhà 08/12 |
| Hub: cách nhận file test, `scripts/engine` | Nhận |
| Hub: ngoại lệ A2 vừa hở vừa thiếu | Nhận nguyên câu |
| Hub: danh sách cố định và chạy mỗi ngày | Nhận |
| Hub: tối đa chín lượt, gộp `retry` và `close` | Nhận |
| Trần giờ: Codex muốn dừng hẳn, Hub muốn chạy nốt | Chạy nốt nhưng không tính xanh; dừng hẳn khi gấp đôi |
| Hub rút cầu dao 24 giờ; bỏ cảnh báo 80% | Bỏ cả hai |

## Không làm đợt này

Quản máy iOS, khoá phạm vi 1.0, sửa `sos score` để tách lỗi app với lỗi bộ kiểm, gỡ bộ kiểm VoiceOver của Ninety-Five.
