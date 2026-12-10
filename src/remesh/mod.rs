use super::{
    ErrorWrapper,
    io::{read_mesh, write_mesh},
};
use clap::Subcommand;
use conspire::{
    geometry::mesh::{IsotropicSizing, Mesh, Remeshing, RemeshingMetric, Tolerance},
    units::Length,
};
use std::time::Instant;

pub const REMESH_DEFAULT_ITERS: usize = 5;
pub const ADAPTIVE_DEFAULT_CURVATURE: f64 = 5.0;
pub const ADAPTIVE_DEFAULT_GRADATION: f64 = 0.5;

#[derive(Subcommand, Debug)]
pub enum MeshRemeshSubcommand {
    /// Applies remeshing to the mesh before output [default mode: uniform]
    Remesh {
        /// Sizing mode [default: uniform]
        #[command(subcommand)]
        mode: Option<MeshRemeshCommands>,
    },
}

#[derive(Subcommand, Debug)]
pub enum MeshRemeshCommands {
    /// Uniform target edge length over the whole mesh
    Uniform {
        /// Number of remeshing iterations
        #[arg(default_value_t = REMESH_DEFAULT_ITERS, long, short = 'n', value_name = "NUM")]
        iterations: usize,

        /// Target edge length [default: mean edge length]
        #[arg(long, short = 's', value_name = "SIZE")]
        size: Option<f64>,
    },

    /// Curvature-adaptive target edge length
    Adaptive {
        /// Number of remeshing iterations
        #[arg(default_value_t = REMESH_DEFAULT_ITERS, long, short = 'n', value_name = "NUM")]
        iterations: usize,

        /// Minimum edge length
        #[arg(long, value_name = "MIN")]
        minimum: f64,

        /// Maximum edge length
        #[arg(long, value_name = "MAX")]
        maximum: f64,

        /// Edges per radian at the local radius of curvature
        #[arg(default_value_t = ADAPTIVE_DEFAULT_CURVATURE, long, short = 'c', value_name = "EDGES")]
        curvature: f64,

        /// Size gradation factor
        #[arg(default_value_t = ADAPTIVE_DEFAULT_GRADATION, long, short = 'g', value_name = "GRAD")]
        gradation: f64,
    },
}

pub fn remesh(
    input: String,
    output: String,
    mode: Option<MeshRemeshCommands>,
    quiet: bool,
) -> Result<(), ErrorWrapper> {
    let mesh = read_mesh(&input, quiet)?;
    let mesh = apply_remeshing(mesh, mode_or_default(mode), quiet)?;
    write_mesh(&output, mesh, quiet)
}

fn mode_or_default(mode: Option<MeshRemeshCommands>) -> MeshRemeshCommands {
    mode.unwrap_or(MeshRemeshCommands::Uniform {
        iterations: REMESH_DEFAULT_ITERS,
        size: None,
    })
}

pub fn apply_remesh_subcommand(
    mesh: Mesh<3>,
    subcommand: MeshRemeshSubcommand,
    quiet: bool,
) -> Result<Mesh<3>, ErrorWrapper> {
    let MeshRemeshSubcommand::Remesh { mode } = subcommand;
    apply_remeshing(mesh, mode_or_default(mode), quiet)
}

pub fn apply_remeshing(
    mesh: Mesh<3>,
    mode: MeshRemeshCommands,
    quiet: bool,
) -> Result<Mesh<3>, ErrorWrapper> {
    let time = Instant::now();
    let remeshing = match mode {
        MeshRemeshCommands::Uniform { iterations, size } => {
            match size {
                Some(length) => crate::echo!(
                    quiet,
                    "   \x1b[1;96mRemeshing\x1b[0m with {iterations} iterations of uniform sizing \
                    (target edge length {length})"
                ),
                None => crate::echo!(
                    quiet,
                    "   \x1b[1;96mRemeshing\x1b[0m with {iterations} iterations of uniform sizing"
                ),
            }
            Remeshing {
                iterations,
                metric: RemeshingMetric::Isotropic(IsotropicSizing::Uniform {
                    length: size.map(Length::meters),
                }),
            }
        }
        MeshRemeshCommands::Adaptive {
            iterations,
            minimum,
            maximum,
            curvature,
            gradation,
        } => {
            crate::echo!(
                quiet,
                "   \x1b[1;96mRemeshing\x1b[0m with {iterations} iterations of adaptive sizing \
                (edge length {minimum}\u{2013}{maximum}, {curvature} edges per radian, gradation {gradation})"
            );
            Remeshing {
                iterations,
                metric: RemeshingMetric::Isotropic(IsotropicSizing::Adaptive {
                    tolerance: relative(curvature),
                    minimum: Length::meters(minimum),
                    maximum: Length::meters(maximum),
                    gradation,
                }),
            }
        }
    };
    let mesh = mesh.remesh(remeshing)?;
    crate::echo!(
        quiet,
        "        \x1b[1;92mDone\x1b[0m {:?} \x1b[2m[{} elements, {} nodes]\x1b[0m",
        time.elapsed(),
        mesh.number_of_elements(),
        mesh.number_of_nodes()
    );
    Ok(mesh)
}

/// The chord-error tolerance, relative to the local radius of curvature, giving `edges` per radian.
pub fn relative(edges: f64) -> Tolerance {
    Tolerance::Relative(1.0 - (1.0 - 1.0 / (3.0 * edges * edges)).max(0.0).sqrt())
}
