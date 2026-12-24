# Model measurement (ticket 03)

Measured on 24.12.2026 on the owner's PC: Intel i7-12700H (14 cores, 20 threads), 15,7 GB memory,
Intel Iris Xe graphics only, so the model runs on the processor.

## What was measured

- **Postings:** the owner's 20 newest saved links that were still online. Twelve of them have
  tasks and qualifications saved in the tracker; those are the answer key for the sections.
  The postings, the answers and per-posting results stay outside the repository.
- **Task:** the page is split into numbered lines. The model answers only with line numbers
  for the company profile, tasks and qualifications, plus the title, company and city. It never
  writes text of its own.
- **Runner:** llama.cpp server b13689 (Windows, CPU), started fresh for each run, temperature 0,
  thinking off, answer shape fixed by a JSON schema.
- **Models:** Qwen3 4B and Qwen3 1.7B, both Q4_K_M.

## Results

| Run | Median per posting | Slowest | Over 60 s | Lines in the right section | Lines in a wrong section | Failed answers | Peak memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.7B, whole page | 16,4 s | 112,8 s | 2 of 20 | 83 % (86 of 104) | 1 of 237 | 0 | 6,0 GB |
| 4B, whole page | 42,0 s | 507,8 s | 6 of 20 | 92 % (96 of 104) | 1 of 264 | 1 | 6,6 GB |
| **4B, page trimmed** | **35,6 s** | **173,8 s** | **7 of 20** | **93 % (97 of 104)** | **0 of 389** | **0** | **6,9 GB** |

- Trimmed means at most 100 lines, starting at the first line that holds the job title.
  Nine in ten trimmed postings finished within 94 s. A build ran on the PC during part of
  the trimmed run, so its times are slightly high.
- Answering with line ranges instead of lists was worse (40 to 49 % right) and was dropped.
- Speed: the 4B reads about 78 tokens a second and writes about 11. The 1.7B reads about 171
  and writes about 26.
- Many lines were put in two sections. The rule is that the later section wins:
  qualifications over tasks over the company profile.
- Most lines the model chose beyond the saved text are real tasks and requirements that were
  not copied into the tracker at the time, plus some contact lines.
- Title, company and city from the model were right about two times in three (4B trimmed:
  14, 15 and 15 of 20). They are used only when they appear word for word on the page.
- The plain downloader read ten of the links in under 0,6 s each and found the page's own job
  data on six of them.

## Against the target

The target was about a minute per link. The trimmed 4B has a median of 36 s; about one link in
three takes longer, up to three minutes. Reading runs in the background ("Hide while reading"),
so a slow link does not block the app.

## Decision

The owner chose **"4B, trim long pages"**. See [decisions.md](decisions.md).
