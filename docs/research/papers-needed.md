# Papers needed

Papers and standards that an agent needed but could not access. The owner fetches them
through the university library into the private folder; copyrighted PDFs never enter the
repository. `cargo xtask status` lists the rows marked `needed` in STATUS.md under "Waiting
for you".

**Adding a row:** search open sources first (the publisher's open-access version, arXiv,
institutional repositories, the authors' pages). If none works, add a row with the full
citation (and the DOI if there is one), why it is needed and the task that needs it, and
the status `needed`. When the owner has fetched it, the status becomes `fetched`.

| Citation | Why | Task | Status |
|---|---|---|---|
| Belytschko, T., Lin, J.I. & Tsay, C.-S. (1984). Explicit algorithms for the nonlinear dynamics of shells. *Computer Methods in Applied Mechanics and Engineering* 42(2):225–251. doi:10.1016/0045-7825(84)90026-4 | The Belytschko–Tsay element: its hourglass control (section 4 and Appendix B) and its element frame (Appendix A), which `docs/theory/shell.md` and `material.md` follow in M1 | FS-105 | fetched |
| Belytschko, T., Wong, B.L. & Chiang, H.-Y. (1992). Advances in one-point quadrature shell elements. *Computer Methods in Applied Mechanics and Engineering* 96(1):93–107. doi:10.1016/0045-7825(92)90100-X | The warping correction and the improved transverse shear, which no open source gives completely | FS-211 | fetched |
| Belytschko, T. & Leviathan, I. (1994). Physical stabilization of the 4-node shell element with one point quadrature. *Computer Methods in Applied Mechanics and Engineering* 113(3–4):321–350. doi:10.1016/0045-7825(94)90052-3 | The physical hourglass stabilization of ADR-0006's fast mode, which replaces the M1 hourglass control in M2 | FS-211 | fetched |
| Lee, J.K., Kinzel, G.L. & Wagoner, R.H. (eds.) (1996). *NUMISHEET'96: Proceedings of the 3rd International Conference on Numerical Simulation of 3-D Sheet Metal Forming Processes*, Dearborn, Michigan. WorldCat OCLC 60219102 | Benchmark B2, the S-rail: its specification (Duarte, J.F. & Barata da Rocha, A., "A brief description of an S-rail benchmark"), the experimental results (EB 2.01 to EB 2.07) and the benchmark committee's summary. Open sources give part of it: Schwarze, Vladimirov & Reese (2011, doi:10.1016/j.cma.2010.07.020) the plan geometry, two of the three materials, and the measured punch force and key points as figures only; Rojek, Oñate & Postek (1998, doi:10.1016/S0924-0136(98)00169-1) an IF steel at 10 kN. The owner requests only the benchmark's pages from the library (2026-12-26) | FS-252 | needed |
| Makinouchi, A., Nakamachi, E., Oñate, E. & Wagoner, R.H. (eds.) (1993). *NUMISHEET'93: Proceedings of the 2nd International Conference on Numerical Simulation of 3-D Sheet Metal Forming Processes*, Isehara, Japan. WorldCat OCLC 634212690 | The 2-D draw bending benchmark (the U-channel): the springback θ1, θ2 and ρ of every laboratory, above all at 19.6 kN; the values at 2.45 kN, as minimum, maximum and mean, are in open sources (Ponthot et al. 2000; Puso 2000). The owner requests the benchmark's pages from the library, with NUMISHEET'96 (2026-12-26) | FS-307 | needed |
| ISO 12004-2:2021. *Metallic materials — Determination of forming-limit curves for sheet and strip — Part 2: Determination of forming-limit curves in the laboratory* | How forming limit curves are measured, for the formability chapter: background, since version 1's diagram uses Keeler's curve (R-RES-04). The owner requests it from the library, with the proceedings (2026-12-26) | FS-405 | needed |
