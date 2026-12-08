# Remesh example: Stanford bunny

The [Unit sphere](sphere.md) page uses an analytic sphere, whose constant
curvature makes uniform and adaptive sizing behave almost identically.  Here, we
work a second, more realistic example: the **Stanford bunny**, a scanned surface
with sharply varying curvature (ears, folds, paws) and, like most raw scans, a
few holes.  It shows how every `remesh` parameter behaves on a real mesh.

The Stanford bunny is a
[classic computer-graphics test model](https://en.wikipedia.org/wiki/Stanford_bunny),
originally scanned by Greg Turk and Marc Levoy at Stanford University in 1994.

## Download

The mesh used here is the cleaned bunny from Alec Jacobson's community
`common-3d-test-models` repository, mirrored on OneDrive for convenience.
Each checksum below shows the first 12 hex characters of the sha256.

- [`stanford-bunny.obj`](https://1drv.ms/u/c/3cc1bee5e2795295/IQAkhtTCdloDT6bG1zXR7Ly-AfRzJU72H6AcklZFKFM0RD4?e=KsuaeZ&download=1)
  (OBJ, 69,451 triangles, sha256 `1eb35d1e21ce...`)
  — hosted at `OneDrive/automesh/data/stanford-bunny.obj`
  - backup: [Alec Jacobson's repository](https://github.com/alecjacobson/common-3d-test-models/blob/master/data/stanford-bunny.obj)

`remesh` reads STL (ASCII or binary), not OBJ, so convert the downloaded file
once with the [`obj_to_binary_stl.py` helper](#helper-obj-to-binary-stl) (shown
at the end of this page), producing `stanford_bunny.stl`.  All commands on this
page use that converted file.

<details open>
<summary>The OBJ to STL conversion command</summary>

```sh
python obj_to_binary_stl.py stanford-bunny.obj stanford_bunny.stl
```

</details>

Alternatively, skip the conversion step and download the same file pre-converted:

- [`stanford_bunny.stl`](https://1drv.ms/u/c/3cc1bee5e2795295/IQBv8OdcUamuTL18jOJJ4suIASblxjU2_Vn_9WSsmF5NDFU?e=egBKFe&download=1)
  (binary STL, pre-converted, sha256 `909348a1c93e...`)
  — hosted at `OneDrive/automesh/data/stanford_bunny.stl`

This is the exact output of the command above; either path produces the same
`stanford_bunny.stl` used throughout the rest of this page.

## The input mesh

![stanford_bunny.png](stanford_bunny.png)

| quantity | symbol | value |
| :--- | :---: | ---: |
| facets (triangles) | $f$ | 69,451 |
| points (vertices) | $v$ | 34,834 |
| edges | $e$ | 104,288 |
| boundary loops (holes) | | 5 |

The triangle edge lengths of the scan cluster near a mean of ≈ 0.0015:

![bunny_edge_histogram.png](bunny_edge_histogram.png)

Unlike the sphere, the bunny is **not watertight**.  It is a single connected,
manifold, genus-0 surface, but it is *open*: the base has five boundary loops
(holes) left by the scanner.  Consequently the closed-surface identities from the
[sphere example](sphere.md#relationship-to-triangular-subdivision) do **not**
hold here:

- $f = 69{,}451$ is **odd**, whereas a closed triangular mesh requires $3f = 2e$
  and therefore an even facet count.
- The Euler characteristic is $v - e + f = 34{,}834 - 104{,}288 + 69{,}451 = -3$
  (equivalently $2 - 2g - b$ with genus $g = 0$ and $b = 5$ holes), rather than
  the $2$ of a closed sphere.

Remeshing handles the open surface without trouble; the boundary loops are
preserved through remeshing.

## Uniform sizing (`--size`)

The target edge length sets the triangle size.  A smaller `--size` produces more,
smaller triangles; a larger `--size` produces fewer, larger triangles.

<details open>
<summary>The uniform <code>remesh</code> commands</summary>

```sh
automesh remesh -i stanford_bunny.stl -o bunny_uniform_fine.stl   uniform -s 0.004 -n 20
automesh remesh -i stanford_bunny.stl -o bunny_uniform_coarse.stl uniform -s 0.006 -n 20
```

</details>

| fine, `-s 0.004` (7,715 facets) | coarse, `-s 0.006` (3,528 facets) |
| :---: | :---: |
| ![bunny_uniform_fine.png](bunny_uniform_fine.png) | ![bunny_uniform_coarse.png](bunny_uniform_coarse.png) |

## Iterations and coarsening (`--iterations`)

The bunny highlights an effect the sphere did not: **coarsening a fine mesh to a
large target edge length is iteration-limited.**  Each pass can only collapse
edges so much, so reaching a coarse target from a dense input takes several
passes.  At the same target `-s 0.006`, five iterations barely coarsen the
69,451-triangle input, while twenty iterations reach the target:

<details open>
<summary>The iteration <code>remesh</code> commands</summary>

```sh
automesh remesh -i stanford_bunny.stl -o bunny_iter_n5.stl        uniform -s 0.006 -n 5
automesh remesh -i stanford_bunny.stl -o bunny_uniform_coarse.stl uniform -s 0.006 -n 20
```

</details>

| `-n 5` (29,826 facets) | `-n 20` (3,528 facets) |
| :---: | :---: |
| ![bunny_iter_n5.png](bunny_iter_n5.png) | ![bunny_uniform_coarse.png](bunny_uniform_coarse.png) |

This is the opposite regime from the sphere, where the input was already near the
target and five iterations sufficed.  When coarsening a dense scan, increase
`--iterations`.

## Uniform vs. adaptive

This is where the bunny differs most from the sphere.  Because the bunny's
curvature varies, *curvature-adaptive* sizing produces a visibly different mesh
from *uniform* sizing at the same triangle budget: adaptive keeps small triangles
on high-curvature features (ears, head, paws) and enlarges them on the smooth
flanks.

A wide edge-length spread (`--minimum 0.002 --maximum 0.040`) accentuates this:
only the highest-curvature regions are refined to the minimum, while everything
smooth relaxes toward the maximum.

<details open>
<summary>The uniform and adaptive <code>remesh</code> commands</summary>

```sh
automesh remesh -i stanford_bunny.stl -o bunny_compare_uniform.stl uniform  -s 0.0036 -n 20
automesh remesh -i stanford_bunny.stl -o bunny_adaptive.stl        adaptive --minimum 0.002 --maximum 0.040 -n 25
```

</details>

> The adaptive renders and facet counts on this page were made with the
> earlier `--tolerance`, an absolute chord error, and have not yet been
> regenerated for `--curvature`.

| uniform (9,541 facets) | adaptive (9,698 facets) |
| :---: | :---: |
| ![bunny_compare_uniform.png](bunny_compare_uniform.png) | ![bunny_adaptive.png](bunny_adaptive.png) |

Both meshes use a similar number of facets, but adaptive spends them where the
surface bends most: the ears, head, and paws are finely triangulated while the
smooth flanks and haunches are left coarse.

## Adaptive curvature (`--curvature`)

`--curvature` is the number of edges per radian of turning at the local radius
of curvature.  For $n$ edges per radian it sets a chord-error tolerance relative
to that radius, $c = 1 - \sqrt{1 - 1/(3n^{2})}$, and the target edge length then
follows the
[Dunyach sizing formula](https://diglib.eg.org/items/bd0987f0-b1d0-45cc-bde4-2a99ebf51946)[^Dunyach_2013],
as implemented in the [`conspire`](https://github.com/mrbuche/conspire.rs) Rust
library[^conspire] on which [`automesh`](https://github.com/autotwin/automesh) is
built:

$$ L = \sqrt{\frac{6\,\varepsilon}{\kappa} - 3\,\varepsilon^{2}}, \qquad \varepsilon = \frac{c}{\kappa}, \qquad \text{clamped to } [\text{minimum},\ \text{maximum}], $$

where $\kappa$ is the local surface curvature (flat regions, $\kappa \to 0$,
take the maximum edge length).  Together these give $L = 1/(n\,\kappa)$: each
edge turns through $1/n$ radians of the surface, whatever its size, so a shape
and a scaled copy of it are remeshed alike.  The default is 5 edges per radian,
about 31 per full circle.

More edges per radian always means shorter edges where the surface curves, so
the facet count rises with `--curvature` until the minimum edge length takes
over, and falls toward the uniform maximum-length mesh as it is lowered.
Sweeping it at fixed `--minimum 0.002 --maximum 0.040 -n 25`:

<details open>
<summary>The three curvature <code>remesh</code> commands</summary>

```sh
automesh remesh -i stanford_bunny.stl -o bunny_tol_tight.stl adaptive --minimum 0.002 --maximum 0.040 -n 25 -c 13
automesh remesh -i stanford_bunny.stl -o bunny_tol_mid.stl   adaptive --minimum 0.002 --maximum 0.040 -n 25 -c 5
automesh remesh -i stanford_bunny.stl -o bunny_tol_loose.stl adaptive --minimum 0.002 --maximum 0.040 -n 25 -c 2
```

</details>

> The plot and renders in this section still show the earlier absolute
> `--tolerance`, whose facet count was U-shaped: remeshing clamped regions
> sharper than $\kappa^{*} = 2/\varepsilon$ to the minimum edge length, so both
> very small and very large tolerances refined the mesh.  With `--curvature`
> the tolerance scales with the local radius and that clamping does not occur.
> They have not yet been regenerated.

![bunny_tolerance.png](bunny_tolerance.png)

| fine, `-c 13` | moderate, `-c 5` | coarse, `-c 2` |
| :---: | :---: | :---: |
| ![bunny_tol_tight.png](bunny_tol_tight.png) | ![bunny_tol_mid.png](bunny_tol_mid.png) | ![bunny_tol_loose.png](bunny_tol_loose.png) |

In practice, set `--minimum`/`--maximum` for the resolution you want and raise
`--curvature` until the curved features are resolved.  The sweep is produced by
the [`remesh_bunny_tolerance.py` script](#curvature-study-script).

## Adaptive size gradation (`--gradation`)

The gradation limits how quickly the target edge length may change between
neighboring triangles.  A small gradation forces a slow, smooth transition, so
the fine triangles near features spread outward across the surface (many more
facets); a large gradation allows a rapid transition, keeping the refinement
localized to the features (fewer facets).  Using the same baseline as above
(`--minimum 0.002 --maximum 0.040 -n 25`):

<details open>
<summary>The two gradation <code>remesh</code> commands</summary>

```sh
automesh remesh -i stanford_bunny.stl -o bunny_adapt_grad_lo.stl adaptive --minimum 0.002 --maximum 0.040 -n 25 -g 0.1
automesh remesh -i stanford_bunny.stl -o bunny_adapt_grad_hi.stl adaptive --minimum 0.002 --maximum 0.040 -n 25 -g 0.9
```

</details>

| `-g 0.1` — gradual (22,086 facets) | `-g 0.9` — sharp (7,016 facets) |
| :---: | :---: |
| ![bunny_adapt_grad_lo.png](bunny_adapt_grad_lo.png) | ![bunny_adapt_grad_hi.png](bunny_adapt_grad_hi.png) |

## Parameters at a glance

| parameter | mode | effect |
| :--- | :--- | :--- |
| `--size` | uniform | target edge length; smaller → more, smaller triangles |
| `--iterations` | both | number of passes; more passes are needed to reach a coarse target from a dense input |
| `--minimum` / `--maximum` | adaptive | bounds on edge length across the surface |
| `--curvature` | adaptive | edges per radian at the local radius of curvature; larger → more facets on curved regions, alike at any size |
| `--gradation` | adaptive | rate the edge length may change between neighbors; smaller → more gradual (more facets), larger → sharper (fewer facets) |

## Figure script

The figures on this page are produced by the following script, which reads each
STL surface and renders it with a matched camera (remapping the bunny's `+y`
up-axis so it stands upright).

<details>
<summary><code>remesh_bunny_figures.py</code></summary>

```python
<!-- cmdrun cat remesh_bunny_figures.py -->
```

</details>

## Curvature study script

The [curvature sweep](#adaptive-curvature---curvature) plot is produced by the
following script, which remeshes the bunny at several `--curvature` values and
records the facet count:

<details>
<summary><code>remesh_bunny_tolerance.py</code></summary>

```python
<!-- cmdrun cat remesh_bunny_tolerance.py -->
```

</details>

## Helper: OBJ to binary STL

The Stanford bunny is distributed as an OBJ, but `remesh` reads STL, not OBJ.
This helper converts the downloaded OBJ to the `stanford_bunny.stl` used above:

<details>
<summary><code>obj_to_binary_stl.py</code></summary>

```python
<!-- cmdrun cat obj_to_binary_stl.py -->
```

</details>

## References

[^Dunyach_2013]: Dunyach M, Vanderhaeghe D, Barthe L, Botsch M. Adaptive remeshing for real-time mesh deformation. In *Eurographics 2013 Short Papers*. 2013. [paper](https://diglib.eg.org/items/bd0987f0-b1d0-45cc-bde4-2a99ebf51946) · [DOI](https://doi.org/10.2312/conf/EG2013/short/029-032)

[^conspire]: Buche MR. *conspire* — a Rust library for computational continuum mechanics, version 0.7.3. [repository](https://github.com/mrbuche/conspire.rs) · [crate](https://docs.rs/crate/conspire)
