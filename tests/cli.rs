//! End-to-end smoke tests driving the compiled binary against fixtures in tests/input.

use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

const BIN: &str = env!("CARGO_BIN_EXE_automesh");

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn input(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("input")
        .join(name)
}

/// The book's unit sphere, the only closed tessellation fixture in the repository.
fn sphere() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("book")
        .join("examples")
        .join("remesh")
        .join("sphere_radius_1.stl")
}

fn out(extension: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "automesh_cli_{}_{id}.{extension}",
        std::process::id()
    ))
}

/// Runs the binary with the given args, asserting success.
fn run(args: &[&str]) {
    let status = Command::new(BIN)
        .args(args)
        .arg("--quiet")
        .status()
        .expect("failed to spawn automesh");
    assert!(status.success(), "command failed: automesh {args:?}");
}

fn assert_nonempty(path: &PathBuf) {
    let metadata = std::fs::metadata(path).expect("output file was not created");
    assert!(metadata.len() > 0, "output file is empty: {path:?}");
}

#[test]
fn mesh_hex_to_exo() {
    let output = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_nonempty(&output);
    // Exodus output is the netCDF-4 (HDF5) container: expect the HDF5 magic.
    let bytes = std::fs::read(&output).expect("output file was not created");
    assert_eq!(
        &bytes[..8],
        b"\x89HDF\r\n\x1a\n",
        "expected a netCDF-4 (HDF5) Exodus file"
    );
}

#[test]
fn mesh_tri_to_stl() {
    let output = out("stl");
    run(&[
        "mesh",
        "tri",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_tri_to_off() {
    let output = out("off");
    run(&[
        "mesh",
        "tri",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_nonempty(&output);
    let bytes = std::fs::read(&output).expect("output file was not created");
    assert!(bytes.starts_with(b"OFF"), "expected an OFF magic header");
}

#[test]
fn mesh_poly_to_vtu() {
    let output = out("vtu");
    run(&[
        "mesh",
        "poly",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-s",
        "5",
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_hexdom_to_vtu() {
    let output = out("vtu");
    run(&[
        "mesh",
        "hexdom",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-s",
        "6",
    ]);
    assert_nonempty(&output);
}

/// Size of the vtu a mesh path writes for the sphere, with an optional `--curvature`.
fn cut_size(element: &str, curvature: Option<&str>) -> u64 {
    let (input, output) = (sphere(), out("vtu"));
    let mut args = vec![
        "mesh",
        element,
        "-i",
        input.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-s",
        "5",
    ];
    if let Some(curvature) = curvature {
        args.extend(["-c", curvature]);
    }
    run(&args);
    std::fs::metadata(&output)
        .expect("output file was not created")
        .len()
}

#[test]
fn mesh_hexdom_curvature_refines() {
    assert!(cut_size("hexdom", Some("10")) > cut_size("hexdom", None));
}

#[test]
fn mesh_poly_curvature_refines() {
    assert!(cut_size("poly", Some("10")) > cut_size("poly", None));
}

#[test]
fn mesh_zero_curvature_disables() {
    for element in ["hex", "hexdom", "poly", "tet"] {
        assert!(cut_size(element, Some("0")) < cut_size(element, None));
    }
}

#[test]
fn mesh_tet_to_vtu() {
    let output = out("vtu");
    run(&[
        "mesh",
        "tet",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-s",
        "5",
        "-c",
        "1.3",
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_tet_uniform_to_vtu() {
    let output = out("vtu");
    run(&[
        "mesh",
        "tet",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--uniform",
        "0.3",
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_tet_rejects_a_segmentation_input() {
    let output = out("vtu");
    let status = Command::new(BIN)
        .args([
            "mesh",
            "tet",
            "-i",
            input("letter_f_3d.npy").to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ])
        .arg("--quiet")
        .status()
        .expect("failed to spawn automesh");
    assert!(!status.success(), "tet meshing accepted a segmentation");
}

/// The faces of a unit cube, wound outward or, when reversed, inward, as an ASCII stl.
fn cube_stl(reversed: bool) -> PathBuf {
    let corners = [
        [0, 0, 0],
        [1, 0, 0],
        [1, 1, 0],
        [0, 1, 0],
        [0, 0, 1],
        [1, 0, 1],
        [1, 1, 1],
        [0, 1, 1],
    ];
    let quads = [
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
        [0, 3, 2, 1],
        [4, 5, 6, 7],
    ];
    let mut stl = String::from("solid cube\n");
    for [a, b, c, d] in quads {
        for [x, y, z] in [[a, b, c], [a, c, d]] {
            let [x, y, z] = if reversed { [x, z, y] } else { [x, y, z] };
            let [p, q, r] = [x, y, z].map(|corner| corners[corner].map(|i| i as f64));
            let (u, v) = (
                [q[0] - p[0], q[1] - p[1], q[2] - p[2]],
                [r[0] - p[0], r[1] - p[1], r[2] - p[2]],
            );
            let normal = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            stl += &format!(
                "facet normal {} {} {}\nouter loop\n",
                normal[0], normal[1], normal[2]
            );
            for [i, j, k] in [p, q, r] {
                stl += &format!("vertex {i} {j} {k}\n");
            }
            stl += "endloop\nendfacet\n";
        }
    }
    stl += "endsolid cube\n";
    let path = out("stl");
    std::fs::write(&path, stl).expect("failed to write the cube");
    path
}

#[test]
fn mesh_rejects_a_tessellation_wound_inward() {
    let inward = cube_stl(true);
    for subcommand in ["hex", "hexdom", "poly", "tet"] {
        let output = Command::new(BIN)
            .args([
                "mesh",
                subcommand,
                "-i",
                inward.to_str().unwrap(),
                "-o",
                out("vtu").to_str().unwrap(),
            ])
            .arg("--quiet")
            .output()
            .expect("failed to spawn automesh");
        assert!(
            !output.status.success(),
            "mesh {subcommand} accepted a tessellation wound inward"
        );
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(
            message.contains("inward-wound shells: 1"),
            "mesh {subcommand} did not say why: {message}"
        );
    }
}

#[test]
fn mesh_accepts_the_same_tessellation_wound_outward() {
    let output = out("vtu");
    run(&[
        "mesh",
        "hexdom",
        "-i",
        cube_stl(false).to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_hex_uniform_to_exo() {
    let output = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--uniform",
        "0.2",
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_hex_uniform_pyramids_snapped_to_vtu() {
    let output = out("vtu");
    run(&[
        "mesh",
        "hex",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--uniform",
        "0.2",
        "--pyramids",
        "0.3",
        "--snap",
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_hex_adaptive_pyramids_to_vtu() {
    let output = out("vtu");
    run(&[
        "mesh",
        "hex",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--scale",
        "3",
        "--pyramids",
        "0.3",
    ]);
    assert_nonempty(&output);
}

/// The number of elements and of element blocks of a sphere meshed with `layers` layers.
fn layered_sphere(element: &str, layers: &str) -> (usize, usize) {
    let output = out("inp");
    run(&[
        "mesh",
        element,
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--uniform",
        "0.2",
        "--layers",
        layers,
    ]);
    let text = std::fs::read_to_string(&output).expect("output file was not created");
    let (mut elements, mut blocks, mut reading) = (0, 0, false);
    for line in text.lines() {
        if line.starts_with('*') {
            reading = line.starts_with("*Element,");
            blocks += usize::from(reading);
        } else if reading {
            elements += 1;
        }
    }
    (elements, blocks)
}

#[test]
fn mesh_stl_adds_the_same_number_of_elements_with_each_layer() {
    for element in ["hex", "tet"] {
        let [one, two, three] = ["1", "2", "3"].map(|layers| layered_sphere(element, layers));
        assert!(two.0 > one.0, "{element}");
        assert_eq!(three.0 - two.0, two.0 - one.0, "{element}");
        assert_eq!([one.1, two.1, three.1], [1; 3], "{element}");
    }
}

#[test]
fn mesh_stl_rejects_layers_where_they_do_not_apply() {
    for element in ["hex", "tet"] {
        assert_stl_rejects(element, &["--layers", "0"]);
    }
    for element in ["hexdom", "poly"] {
        assert_stl_rejects(element, &["--layers", "2"]);
    }
    assert_stl_rejects("hex", &["--layers", "2", "--pyramids", "0.3"]);
    let output = out("vtu");
    let status = Command::new(BIN)
        .args(["mesh", "hex", "--layers", "2", "-i"])
        .arg(input("letter_f_3d.npy"))
        .arg("-o")
        .arg(&output)
        .arg("--quiet")
        .status()
        .expect("failed to spawn automesh");
    assert!(!status.success(), "a segmentation accepted --layers");
}

#[test]
fn mesh_hexdom_uniform_to_vtu() {
    let output = out("vtu");
    run(&[
        "mesh",
        "hexdom",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--uniform",
        "0.2",
    ]);
    assert_nonempty(&output);
}

#[test]
fn mesh_uniform_rejects_a_segmentation_input() {
    let output = out("exo");
    let status = Command::new(BIN)
        .args([
            "mesh",
            "hex",
            "-i",
            input("letter_f_3d.npy").to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "--uniform",
            "0.2",
        ])
        .arg("--quiet")
        .status()
        .expect("failed to spawn automesh");
    assert!(!status.success(), "uniform meshing accepted a segmentation");
}

#[test]
fn smooth_poly() {
    let vtu = out("vtu");
    run(&[
        "mesh",
        "poly",
        "-i",
        sphere().to_str().unwrap(),
        "-o",
        vtu.to_str().unwrap(),
        "-s",
        "5",
    ]);
    let output = out("vtu");
    let metrics = out("csv");
    run(&[
        "smooth",
        "-i",
        vtu.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-n",
        "5",
        "--metrics",
        metrics.to_str().unwrap(),
    ]);
    assert_nonempty(&output);
    // Polyhedra have no Verdict metrics, so every column is NaN rather than a panic.
    let table = std::fs::read_to_string(&metrics).expect("metrics file was not created");
    let mut rows = table.lines().skip(1).peekable();
    assert!(rows.peek().is_some(), "metrics file has no rows");
    rows.for_each(|row| {
        assert!(
            row.split(',').all(|value| value.trim() == "NaN"),
            "expected all-NaN row, got {row:?}"
        )
    });
}

#[test]
fn convert_mesh_exo_to_inp() {
    let exo = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        exo.to_str().unwrap(),
    ]);
    let inp = out("inp");
    run(&[
        "convert",
        "mesh",
        "-i",
        exo.to_str().unwrap(),
        "-o",
        inp.to_str().unwrap(),
    ]);
    assert_nonempty(&inp);
}

#[test]
fn convert_mesh_off_to_inp() {
    let off = out("off");
    run(&[
        "mesh",
        "tri",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        off.to_str().unwrap(),
    ]);
    let inp = out("inp");
    run(&[
        "convert",
        "mesh",
        "-i",
        off.to_str().unwrap(),
        "-o",
        inp.to_str().unwrap(),
    ]);
    assert_nonempty(&inp);
}

#[test]
fn convert_mesh_off_rejects_hexahedra() {
    let exo = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        exo.to_str().unwrap(),
    ]);
    let off = out("off");
    let status = Command::new(BIN)
        .args([
            "convert",
            "mesh",
            "-i",
            exo.to_str().unwrap(),
            "-o",
            off.to_str().unwrap(),
        ])
        .arg("--quiet")
        .status()
        .expect("failed to spawn automesh");
    assert!(!status.success(), ".off accepted a hexahedral mesh");
}

#[test]
fn convert_segmentation_npy_to_spn() {
    let output = out("spn");
    run(&[
        "convert",
        "segmentation",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_nonempty(&output);
}

#[test]
fn metrics_csv_and_npy() {
    let exo = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        exo.to_str().unwrap(),
    ]);
    for extension in ["csv", "npy"] {
        let metrics = out(extension);
        run(&[
            "metrics",
            "-i",
            exo.to_str().unwrap(),
            "-o",
            metrics.to_str().unwrap(),
        ]);
        assert_nonempty(&metrics);
    }
}

#[test]
fn smooth_taubin() {
    let inp = out("inp");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        inp.to_str().unwrap(),
    ]);
    let output = out("inp");
    run(&[
        "smooth",
        "-i",
        inp.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-n",
        "5",
    ]);
    assert_nonempty(&output);
}

#[test]
fn remesh_triangles() {
    let stl = out("stl");
    run(&[
        "mesh",
        "tri",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        stl.to_str().unwrap(),
    ]);
    let output = out("stl");
    run(&[
        "remesh",
        "-i",
        stl.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "uniform",
        "-n",
        "2",
    ]);
    assert_nonempty(&output);
}

#[test]
fn segment_mesh_to_segmentation() {
    let exo = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        exo.to_str().unwrap(),
    ]);
    let output = out("npy");
    run(&[
        "segment",
        "-i",
        exo.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-s",
        "1.0",
    ]);
    assert_nonempty(&output);
}

#[test]
fn diff_segmentations() {
    let output = out("npy");
    run(&[
        "diff",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert_nonempty(&output);
}

#[test]
fn extract_subrange() {
    let output = out("npy");
    run(&[
        "extract",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--xmin",
        "0",
        "--xmax",
        "1",
        "--ymin",
        "0",
        "--ymax",
        "1",
        "--zmin",
        "0",
        "--zmax",
        "1",
    ]);
    assert_nonempty(&output);
}

#[test]
fn defeature_segmentation() {
    let output = out("npy");
    run(&[
        "defeature",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--min",
        "1",
    ]);
    assert_nonempty(&output);
}

/// A tessellation input skips the reader that once printed the banner.
#[test]
fn mesh_hex_stl_prints_banner_once() {
    let output = out("exo");
    let result = Command::new(BIN)
        .args([
            "mesh",
            "hex",
            "-i",
            sphere().to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "--uniform",
            "0.2",
        ])
        .output()
        .expect("failed to spawn automesh");
    assert!(result.status.success(), "command failed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    let banner = concat!("automesh ", env!("CARGO_PKG_VERSION"));
    assert_eq!(stdout.matches(banner).count(), 1, "stdout was: {stdout}");
}

/// Clap rejects a bad method while parsing, before any file is read or written.
#[test]
fn smooth_rejects_an_unknown_method() {
    let output = out("exo");
    let result = Command::new(BIN)
        .args([
            "mesh",
            "hex",
            "-i",
            input("letter_f_3d.npy").to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "smooth",
            "-m",
            "bogus",
        ])
        .output()
        .expect("failed to spawn automesh");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(2), "stderr was: {stderr}");
    assert!(
        stderr.contains("invalid value 'bogus'"),
        "stderr was: {stderr}"
    );
    assert!(
        result.stdout.is_empty(),
        "the command did work before failing"
    );
    assert!(!output.exists(), "the command wrote an output file");
}

#[test]
fn smooth_accepts_method_spellings() {
    let inp = out("inp");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        inp.to_str().unwrap(),
    ]);
    for method in [
        "Laplace",
        "laplace",
        "Laplacian",
        "laplacian",
        "Taubin",
        "taubin",
    ] {
        let output = out("inp");
        run(&[
            "smooth",
            "-i",
            inp.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-n",
            "2",
            "-m",
            method,
        ]);
        assert_nonempty(&output);
    }
}

fn assert_parts(output: &Path, parts: usize) {
    let width = parts.to_string().len();
    (0..parts).for_each(|rank| {
        assert_nonempty(&PathBuf::from(format!(
            "{}.{parts}.{rank:0width$}",
            output.display()
        )))
    });
}

#[test]
fn partition_rcb_and_rib_to_exo() {
    let source = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        source.to_str().unwrap(),
    ]);
    ["rcb", "rib"].into_iter().for_each(|method| {
        let output = out("exo");
        run(&[
            "partition",
            "-i",
            source.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-m",
            method,
            "-n",
            "3",
            "-j",
            "2",
        ]);
        assert_parts(&output, 3);
    });
}

#[test]
fn partition_box_to_exo() {
    let source = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        source.to_str().unwrap(),
    ]);
    let output = out("exo");
    run(&[
        "partition",
        "-i",
        source.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-m",
        "box",
        "-d",
        "2",
        "1",
        "1",
    ]);
    assert_parts(&output, 2);
}

#[test]
fn partition_rejects_non_exo_output() {
    let source = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        source.to_str().unwrap(),
    ]);
    let result = Command::new(BIN)
        .args([
            "partition",
            "-i",
            source.to_str().unwrap(),
            "-o",
            out("vtu").to_str().unwrap(),
            "-n",
            "3",
        ])
        .output()
        .expect("failed to spawn automesh");
    assert!(!result.status.success());
}

#[test]
fn partition_rejects_missing_parts() {
    let source = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        source.to_str().unwrap(),
    ]);
    let result = Command::new(BIN)
        .args([
            "partition",
            "-i",
            source.to_str().unwrap(),
            "-o",
            out("exo").to_str().unwrap(),
        ])
        .output()
        .expect("failed to spawn automesh");
    assert!(!result.status.success());
}

fn hex_source() -> PathBuf {
    let source = out("exo");
    run(&[
        "mesh",
        "hex",
        "-i",
        input("letter_f_3d.npy").to_str().unwrap(),
        "-o",
        source.to_str().unwrap(),
    ]);
    source
}

#[test]
fn partition_as_polyhedra_to_exo_and_vtu() {
    let source = hex_source();
    [("rcb", "exo"), ("rib", "exo"), ("rcb", "vtu")]
        .into_iter()
        .for_each(|(method, extension)| {
            let output = out(extension);
            run(&[
                "partition",
                "--as-polyhedra",
                "-i",
                source.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "-m",
                method,
                "-n",
                "3",
            ]);
            assert_nonempty(&output);
        });
}

#[test]
fn partition_as_polyhedra_box_to_exo() {
    let source = hex_source();
    let output = out("exo");
    run(&[
        "partition",
        "--as-polyhedra",
        "-i",
        source.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-m",
        "box",
        "-d",
        "2",
        "1",
        "1",
    ]);
    assert_nonempty(&output);
}

#[test]
fn partition_as_polyhedra_rejects_unsupported_output() {
    let source = hex_source();
    let result = Command::new(BIN)
        .args([
            "partition",
            "--as-polyhedra",
            "-i",
            source.to_str().unwrap(),
            "-o",
            out("inp").to_str().unwrap(),
            "-n",
            "3",
        ])
        .output()
        .expect("failed to spawn automesh");
    assert!(!result.status.success());
}

/// Runs `mesh <element>` on the sphere tessellation with extra flags, asserting failure.
fn assert_stl_rejects(element: &str, flags: &[&str]) {
    let output = out("vtu");
    let status = Command::new(BIN)
        .args([
            "mesh",
            element,
            "-i",
            sphere().to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ])
        .args(flags)
        .arg("--quiet")
        .status()
        .expect("failed to spawn automesh");
    assert!(!status.success(), "mesh {element} accepted {flags:?}");
}

#[test]
fn mesh_hex_stl_rejects_levels() {
    assert_stl_rejects("hex", &["-l", "3"]);
}

#[test]
fn mesh_tet_stl_rejects_levels() {
    assert_stl_rejects("tet", &["-l", "3"]);
}

#[test]
fn mesh_tet_stl_rejects_weak() {
    assert_stl_rejects("tet", &["--weak"]);
}

#[test]
fn mesh_stl_rejects_segmentation_flags() {
    for element in ["hex", "tet", "hexdom", "poly"] {
        assert_stl_rejects(element, &["-r", "1", "2"]);
        assert_stl_rejects(element, &["-d", "5"]);
        assert_stl_rejects(element, &["-x", "3"]);
    }
}

/// The help printed for the given args.
fn help(args: &[&str]) -> String {
    let result = Command::new(BIN)
        .args(args)
        .arg("--help")
        .output()
        .expect("failed to spawn automesh");
    assert!(result.status.success(), "help failed: automesh {args:?}");
    String::from_utf8(result.stdout).expect("help is not utf-8")
}

/// The description of the input option, which is on the same or the next line of the help.
fn input_help(args: &[&str]) -> String {
    let text = help(args);
    let start = text.find("-i, --input <FILE>").expect("no input option");
    let mut lines = text[start..].lines();
    let description = lines.next().unwrap().split("<FILE>").nth(1).unwrap().trim();
    if description.is_empty() {
        lines.next().unwrap().trim().to_string()
    } else {
        description.to_string()
    }
}

#[test]
fn help_says_mesh_is_made_from_a_tessellation_too() {
    assert!(
        help(&[]).contains("Creates a finite element mesh from a segmentation or tessellation")
    );
}

#[test]
fn help_lists_mesh_among_the_mesh_inputs() {
    for args in [
        &["convert", "mesh"][..],
        &["metrics"],
        &["remesh"],
        &["segment"],
        &["smooth"],
    ] {
        assert!(
            input_help(args).contains("(exo | inp | mesh | off | stl | vtu)"),
            "automesh {args:?}"
        );
    }
    assert!(
        help(&["convert", "mesh"]).contains(
            "(exo | inp | mesh | off | stl | vtu) -> (exo | inp | mesh | off | stl | vtu)"
        )
    );
}

#[test]
fn mesh_help_names_the_inputs_each_mode_accepts() {
    let hex = input_help(&["mesh", "hex"]);
    assert!(hex.contains("Segmentation (npy | spn) or tessellation (stl)"));
    for mode in ["hexdom", "poly", "tet"] {
        let text = input_help(&["mesh", mode]);
        assert!(text.contains("Tessellation (stl) input file"), "{mode}");
        assert!(!text.contains("Segmentation"), "{mode}");
    }
    let tri = input_help(&["mesh", "tri"]);
    assert!(tri.contains("Segmentation (npy | spn) input file"));
    assert!(!tri.contains("tessellation"));
}

#[test]
fn help_gives_the_commands_that_cut_a_larger_default_margin() {
    for (element, default) in [
        ("hex", "0.25"),
        ("tet", "0.25"),
        ("hexdom", "2.25"),
        ("poly", "2.25"),
    ] {
        let text = help(&["mesh", element]);
        let start = text.find("--margin <FRACTION>").expect("no margin option");
        let rest = &text[start..];
        let value = rest.split("[default: ").nth(1).expect("no default");
        assert_eq!(value.split(']').next(), Some(default), "mesh {element}");
    }
}

#[test]
fn mesh_stl_rejects_a_margin_of_zero() {
    for element in ["hex", "tet", "hexdom", "poly"] {
        assert_stl_rejects(element, &["--margin", "0"]);
    }
}
