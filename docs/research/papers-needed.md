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
| Lee, J.K., Kinzel, G.L. & Wagoner, R.H. (eds.) (1996). *NUMISHEET'96: Proceedings of the 3rd International Conference on Numerical Simulation of 3-D Sheet Metal Forming Processes*, Dearborn, Michigan | The S-rail benchmark: its full specification and the measured draw-in and thinning | FS-252 | needed |
| Makinouchi, A., Nakamachi, E., Oñate, E. & Wagoner, R.H. (eds.) (1993). *NUMISHEET'93: Proceedings of the 2nd International Conference on Numerical Simulation of 3-D Sheet Metal Forming Processes*, Isehara, Japan | The U-channel benchmark: the experiments and their scatter, for the springback validation | FS-307 | needed |
| ISO 12004-2:2021. *Metallic materials — Determination of forming-limit curves for sheet and strip — Part 2: Determination of forming-limit curves in the laboratory* | How forming limit curves are measured, for the formability chapter and the FLD tasks | FS-405 | needed |
