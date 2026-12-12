# Research notes

The research behind FormSim's plan, and the literature its theory chapters build on.

| File | Content |
|---|---|
| [01-fe-methods.md](01-fe-methods.md) | Shell element, explicit integration and mass scaling, contact, adaptivity, springback, verification and validation |
| [02-materials-and-fld.md](02-materials-and-fld.md) | Yield functions, hardening, plane-stress return mapping, forming limit curves and zones, strain measures |
| [03-rust-ecosystem-meshing-formats.md](03-rust-ecosystem-meshing-formats.md) | Rust crates for linear algebra, parallelism, GUI and meshing; result files; packaging and signing |
| [04-solidworks-2026-api.md](04-solidworks-2026-api.md) | The SOLIDWORKS 2026 add-in API: .NET version, registration, selection, tessellation, task panes |
| [papers-needed.md](papers-needed.md) | Papers and standards the agents could not access; the owner fetches them |

The four reports were written by research agents during the planning session in December
2026. They are snapshots: crate versions and prices date from then. Where a report and the
project's decisions differ, SPEC.md, ARCHITECTURE.md and the ADRs in `docs/decisions/` win.

## How to use the literature

- Theory chapters in `docs/theory/` cite the original literature below, not vendor manuals.
- Look for open versions first: the publisher's open-access version, arXiv, institutional
  repositories, the authors' pages.
- A source you cannot access goes into [papers-needed.md](papers-needed.md), with the task
  that needs it. Copyrighted PDFs never enter the repository.

## Literature list

The tags say which report discusses a source: [FE] report 01, [MAT] report 02.

### Shell elements

- Belytschko, T., Lin, J.I. & Tsay, C.-S. (1984). Explicit algorithms for the nonlinear
  dynamics of shells. *Comput. Methods Appl. Mech. Eng.* 42:225–251. [FE]
- Belytschko, T., Wong, B.L. & Chiang, H.-Y. (1992). Advances in one-point quadrature shell
  elements. *Comput. Methods Appl. Mech. Eng.* 96:93–107. [FE]
- Belytschko, T. & Leviathan, I. (1994). Physical stabilization of the 4-node shell element
  with one point quadrature. *Comput. Methods Appl. Mech. Eng.* 113:321–350. [FE]
- Dvorkin, E.N. & Bathe, K.-J. (1984). A continuum mechanics based four-node shell element
  for general non-linear analysis. *Eng. Comput.* 1:77–88. doi:10.1108/eb023562 [FE]
- Flanagan, D.P. & Belytschko, T. (1981). A uniform strain hexahedron and quadrilateral with
  orthogonal hourglass control. *Int. J. Numer. Methods Eng.* 17:679–706.
- Oñate, E., Flores, F.G. & Neamtu, L. (2007). Enhanced rotation-free basic shell triangle.
  doi:10.1007/978-1-4020-6577-4_14 [FE]
- Pagani, M., Reese, S. & Perego, U. (2014). Computationally efficient explicit nonlinear
  analyses using reduced integration-based solid-shell finite elements. *Comput. Methods
  Appl. Mech. Eng.* 268:141–159. [FE]
- Belytschko, T., Liu, W.K., Moran, B. & Elkhodary, K. (2014). *Nonlinear Finite Elements for
  Continua and Structures*, 2nd ed. Wiley. The implementers' textbook. [FE]

### Explicit integration and mass scaling

- Olovsson, L., Simonsson, K. & Unosson, M. (2005). Selective mass scaling for explicit
  finite element analyses. *Int. J. Numer. Methods Eng.* 63:1436. doi:10.1002/nme.1293
  [FE]
- Tkachuk, A. & Bischoff, M. (2015). Direct and sparse construction of consistent inverse
  mass matrices: general variational formulation and application to selective mass scaling.
  *Int. J. Numer. Methods Eng.* 101:435–469. [FE]
- Cocchetti, G., Pagani, M. & Perego, U. (2013). Selective mass scaling and critical
  time-step estimate for explicit dynamics analyses with solid-shell elements. *Comput.
  Struct.* 127:39–52. [FE]

### Contact and tool surfaces

- Nagata, T. (2005). Simple local interpolation of surfaces using normal vectors.
  *Comput. Aided Geom. Des.* 22:327–347. [FE]
- Neto, D.M. et al. (2013). Improving Nagata patch interpolation applied for tool surface
  description in sheet metal forming simulation. *Comput.-Aided Des.* 45:639–656.
  doi:10.1016/j.cad.2012.10.046. Nagata patches with CAD normals, and their degenerate
  cases. [FE]
- Neto, D.M. et al. (2014). Applying Nagata patches to smooth discretized surfaces used in 3D
  frictional contact problems. *Comput. Methods Appl. Mech. Eng.* 271:296. [FE]
- Neto, D.M., Oliveira, M.C. & Menezes, L.F. (2017). Surface smoothing procedures in
  computational contact mechanics. *Arch. Comput. Methods Eng.* 24:37. [FE]
- Hama, T. et al. (2008). Finite-element simulation of springback in sheet metal forming
  using local interpolation for tool surfaces. *Int. J. Mech. Sci.* 50:175–192. [FE]
- Hol, J., Cid Alfaro, M.V., de Rooij, M.B. & Meinders, T. (2012). Advanced friction
  modeling for sheet metal forming. *Wear* 286–287:66–78. [FE]

### Adaptivity

- Belytschko, T., Wong, B.L. & Plaskacz, E.J. (1989). Fission–fusion adaptivity in finite
  elements for nonlinear dynamics of shells. *Comput. Struct.* 33:1307. [FE]
- Schweizerhof, K. et al. (2000). 6th International LS-DYNA Users Conference.
  <https://publikationen.bibliothek.kit.edu/16432000/809922> (refinement strategies and
  their cost). [FE]

### Materials and stress integration

- Hill, R. (1948). A theory of the yielding and plastic flow of anisotropic metals.
  *Proc. R. Soc. Lond. A* 193:281–297. doi:10.1098/rspa.1948.0045 [MAT]
- Barlat, F. & Lian, J. (1989). Plastic behavior and stretchability of sheet metals. Part I:
  A yield function for orthotropic sheets under plane stress conditions. *Int. J. Plast.*
  5:51–66. [MAT]
- Barlat, F. et al. (2003). Plane stress yield function for aluminum alloy sheets, part 1:
  theory. *Int. J. Plast.* 19:1297–1319. [MAT]
- Swift, H.W. (1952). Plastic instability under plane stress. *J. Mech. Phys. Solids* 1:1–18.
- Voce, E. (1948). The relationship between stress and strain for homogeneous deformation.
  *J. Inst. Met.* 74:537–562.
- Hockett, J.E. & Sherby, O.D. (1975). Large strain deformation of polycrystalline metals at
  low homologous temperatures. *J. Mech. Phys. Solids* 23:87–98.
- Simo, J.C. & Taylor, R.L. (1986). A return mapping algorithm for plane stress
  elastoplasticity. *Int. J. Numer. Methods Eng.* 22:649–670. [MAT]
- Simo, J.C. & Hughes, T.J.R. (1998). *Computational Inelasticity*. Springer.
- Scherzinger, W.M. (2017). A return mapping algorithm for isotropic and anisotropic
  plasticity models using a line search method. *Comput. Methods Appl. Mech. Eng.*
  317:526. Slides: <https://www.osti.gov/servlets/purl/1365323> [MAT]
- Pérez-Foguet, A. & Armero, F. (2002). On the formulation of closest-point projection
  algorithms in elastoplasticity, part II. *Int. J. Numer. Methods Eng.* 53. [MAT]
- Hughes, T.J.R. & Winget, J. (1980). Finite rotation effects in numerical integration of
  rate constitutive equations arising in large-deformation analysis. *Int. J. Numer.
  Methods Eng.* 15:1862–1867. [MAT]
- Dienes, J.K. (1979). On the analysis of rotation and stress rate in deforming bodies.
  *Acta Mech.* 32:217–232. [MAT]
- Chaboche, J.-L. (1986). Time-independent constitutive theories for cyclic plasticity.
  *Int. J. Plast.* 2:149–188. [MAT]
- Yoshida, F. & Uemori, T. (2002). A model of large-strain cyclic plasticity describing the
  Bauschinger effect and workhardening stagnation. *Int. J. Plast.* 18:661–686. [MAT]
- Yoshida, F., Uemori, T. & Fujiwara, K. (2002). Elastic–plastic behavior of steel sheets
  under in-plane cyclic tension–compression at large strain. *Int. J. Plast.* 18:633–659.
  [MAT]

### Formability

- Keeler, S.P. & Brazier, W.G. (1975). Relationship between laboratory material
  characterization and press-shop formability. *Proc. Microalloying 75*, 517–530. [MAT]
- Marciniak, Z. & Kuczynski, K. (1967). Limit strains in the processes of stretch-forming
  sheet metal. *Int. J. Mech. Sci.* 9:609–620. [MAT]
- Hutchinson, J.W. & Neale, K.W. (1978). Sheet necking II: time-independent behavior. In
  *Mechanics of Sheet Metal Forming*, Plenum. [MAT]
- ISO 12004-2:2021, forming-limit curves in the laboratory (see papers-needed.md). [MAT]

### Springback

- Lee, S.W., Yoon, J.W. & Yang, D.Y. (1999). Comparative investigation into the dynamic
  explicit and the static implicit method for springback of sheet metal stamping.
  *Eng. Comput.* 16:347. [FE]
- Wagoner, R.H. & Li, M. (2007). Simulation of springback: through-thickness integration.
  *Int. J. Plast.* 23:345. [FE]
- Burchitz, I.A. & Meinders, T. (2008). Adaptive through-thickness integration for
  accurate springback prediction. *Int. J. Numer. Methods Eng.* 75:533–554. [FE]

### Verification and validation benchmarks

- MacNeal, R.H. & Harder, R.L. (1985). A proposed standard set of problems to test finite
  element accuracy. *Finite Elem. Anal. Des.* 1:3–20. [FE]
- Sze, K.Y., Liu, X.H. & Lo, S.H. (2004). Popular benchmark problems for geometric nonlinear
  analysis of shells. *Finite Elem. Anal. Des.* 40:1551–1569.
  <https://hub.hku.hk/bitstream/10722/54269/2/92945.pdf> [FE]
- Krysl, P. & Chen, J.-S. (2022). doi:10.1007/s11831-022-09798-5 (Scordelis–Lo reference
  values). [FE]
- NUMISHEET'93 U-channel and NUMISHEET'96 S-rail: see papers-needed.md. [FE]
- Habraken, A.M. et al. (2022), on the ESAFORM-2021 cup drawing benchmark. *Int. J. Mater.
  Form.* 15:61 (open access). [FE]
- NUMISHEET 2016 benchmarks: *J. Phys. Conf. Ser.* 734 (open access). NUMISHEET 2025 T-node
  benchmark: doi:10.5281/zenodo.17662411 (CC BY 4.0). [FE]
- Yoon, J.W., Dick, R.E. & Barlat, F. (2011). *Int. J. Plast.* 27:1165 (analytic earing).
  Coër, J. et al., arXiv:1703.10126 (AA5754-O cup and split ring). [MAT]

### Geometry, search and numerics infrastructure

- Ericson, C. (2005). *Real-Time Collision Detection*. Morgan Kaufmann. Closest point on a
  triangle, bounding-volume hierarchies.
- Möller, T. & Trumbore, B. (1997). Fast, minimum storage ray-triangle intersection.
  *J. Graph. Tools* 2(1):21–28.
- Higham, N.J. (1993). The accuracy of floating point summation. *SIAM J. Sci. Comput.*
  14:783–799. Why summation order changes the result.
- Steele, G.L., Lea, D. & Flood, C.H. (2014). Fast splittable pseudorandom number
  generators. *OOPSLA '14*. The SplitMix64 generator.
