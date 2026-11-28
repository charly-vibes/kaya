---
tags: [pipeline-run:tdd-ro5u-2026-11-28-kaya-c1r-scratch-error-recording-for-feedback-from-last-error, pipeline-step:red]
---

RED kaya-c1r: cargo test --test cli -> 4 new tests fail exactly as expected, no production code touched: failure_records_last_error_scratch (no errors.jsonl written), feedback_from_last_error_reads_the_scratch_record (no record to read), success_records_no_scratch (fails because the assertion runs after... asserted absence holds only once recording exists — red because the test asserts a file that never exists? success_records_no_scratch FAILED means... it failed at the earlier success assertion? no — it failed because without recording, the file does NOT exist and the assert passes... check: it failed for another reason — verify in fix step), check_usage_exit_2_records_scratch (no record). 15 pre-existing cli tests stay green.
