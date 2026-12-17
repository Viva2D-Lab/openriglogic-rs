//! Rust bindings for Epic Games' OpenRigLogic and DNA libraries.
//!
//! # Example
//! ```no_run
//! use openriglogic::{Configuration, DataLayer, DnaReader, RigLogic};
//!
//! let dna = DnaReader::from_file("character.dna", DataLayer::All)?;
//! let rl = RigLogic::new(&dna, &Configuration::default())?;
//! let mut inst = rl.create_instance()?;
//!
//! inst.set_raw_control(0, 0.75);
//! inst.calculate();
//!
//! let joints = inst.joint_outputs();
//! let blendshapes = inst.blendshape_outputs();
//! # Ok::<(), openriglogic::Error>(())
//! ```

pub mod dna;
pub mod rig;
pub mod writer;

use std::fmt;
use std::slice;
use std::str;

pub use dna::{
    Archetype, CoordinateSystem, CoordinateSystemTransformPolicy, DataLayer, DnaLoadConfig,
    DnaReader, FaceWindingOrder, Gender, MeshBlendShapeChannelMapping, RotationUnit,
    TranslationUnit, UnknownLayerPolicy,
};
pub use rig::{RigInstance, RigLogic};
pub use writer::DnaWriter;

/// Error returned by OpenRigLogic operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidPath(String),
    OpenRigLogic(String),
    IndexOutOfBounds { index: usize, len: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath(msg) => write!(f, "invalid DNA path: {msg}"),
            Self::OpenRigLogic(msg) => write!(f, "OpenRigLogic error: {msg}"),
            Self::IndexOutOfBounds { index, len } => {
                write!(f, "index {index} out of bounds for length {len}")
            }
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// CPU calculation backend used by RigLogic.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum CalculationType {
    Scalar = 0,
    Sse = 1,
    Avx = 2,
    Neon = 3,
    AnyVector = 4,
    Avx512f = 5,
}

impl CalculationType {
    pub(crate) fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Scalar,
            1 => Self::Sse,
            2 => Self::Avx,
            3 => Self::Neon,
            5 => Self::Avx512f,
            _ => Self::AnyVector,
        }
    }
}

/// Floating-point storage precision for vectorized joint evaluation.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum FloatingPointType {
    Float = 0,
    HalfFloat = 1,
}

impl FloatingPointType {
    pub(crate) fn from_u8(v: u8) -> Self {
        if v == 1 {
            Self::HalfFloat
        } else {
            Self::Float
        }
    }
}

/// Floating-point reproducibility model.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum FloatingPointModel {
    Precise = 0,
    Fast = 1,
}

impl FloatingPointModel {
    pub(crate) fn from_u8(v: u8) -> Self {
        if v == 1 {
            Self::Fast
        } else {
            Self::Precise
        }
    }
}

/// Output rotation representation for joint transforms.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum RotationType {
    /// 9 floats per joint: `[tx, ty, tz, rx, ry, rz, sx, sy, sz]`.
    EulerAngles = 3,
    /// 10 floats per joint: `[tx, ty, tz, qx, qy, qz, qw, sx, sy, sz]`.
    Quaternions = 4,
}

/// Runtime configuration passed to [`RigLogic::new`].
#[derive(Debug, Clone, PartialEq)]
pub struct Configuration {
    pub calculation_type: CalculationType,
    pub floating_point_type: FloatingPointType,
    pub floating_point_model: FloatingPointModel,
    pub rotation_type: RotationType,
    pub load_joints: bool,
    pub load_blendshapes: bool,
    pub load_animated_maps: bool,
    pub load_ml_behavior: bool,
    pub load_rbf_behavior: bool,
    pub load_twist_swing_behavior: bool,
    pub translation_pruning_threshold: f32,
    pub rotation_pruning_threshold: f32,
    pub scale_pruning_threshold: f32,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            calculation_type: CalculationType::AnyVector,
            floating_point_type: FloatingPointType::Float,
            floating_point_model: FloatingPointModel::Precise,
            rotation_type: RotationType::EulerAngles,
            load_joints: true,
            load_blendshapes: true,
            load_animated_maps: true,
            load_ml_behavior: true,
            load_rbf_behavior: true,
            load_twist_swing_behavior: true,
            translation_pruning_threshold: 0.0,
            rotation_pruning_threshold: 0.0,
            scale_pruning_threshold: 0.0,
        }
    }
}

impl Configuration {
    pub(crate) fn to_sys(&self) -> openriglogic_sys::OrlConfig {
        openriglogic_sys::OrlConfig {
            calculation_type: self.calculation_type as u8,
            floating_point_type: self.floating_point_type as u8,
            floating_point_model: self.floating_point_model as u8,
            rotation_type: self.rotation_type as u8,
            load_joints: u8::from(self.load_joints),
            load_blendshapes: u8::from(self.load_blendshapes),
            load_animated_maps: u8::from(self.load_animated_maps),
            load_ml_behavior: u8::from(self.load_ml_behavior),
            load_rbf_behavior: u8::from(self.load_rbf_behavior),
            load_twist_swing_behavior: u8::from(self.load_twist_swing_behavior),
            translation_pruning_threshold: self.translation_pruning_threshold,
            rotation_pruning_threshold: self.rotation_pruning_threshold,
            scale_pruning_threshold: self.scale_pruning_threshold,
        }
    }

    pub(crate) fn from_sys(cfg: &openriglogic_sys::OrlConfig) -> Self {
        Self {
            calculation_type: CalculationType::from_u8(cfg.calculation_type),
            floating_point_type: FloatingPointType::from_u8(cfg.floating_point_type),
            floating_point_model: FloatingPointModel::from_u8(cfg.floating_point_model),
            rotation_type: if cfg.rotation_type == 4 {
                RotationType::Quaternions
            } else {
                RotationType::EulerAngles
            },
            load_joints: cfg.load_joints != 0,
            load_blendshapes: cfg.load_blendshapes != 0,
            load_animated_maps: cfg.load_animated_maps != 0,
            load_ml_behavior: cfg.load_ml_behavior != 0,
            load_rbf_behavior: cfg.load_rbf_behavior != 0,
            load_twist_swing_behavior: cfg.load_twist_swing_behavior != 0,
            translation_pruning_threshold: cfg.translation_pruning_threshold,
            rotation_pruning_threshold: cfg.rotation_pruning_threshold,
            scale_pruning_threshold: cfg.scale_pruning_threshold,
        }
    }
}

/// Summary statistics collected via [`RigInstance::collect_calculation_stats`].
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Stats {
    pub calculation_type: CalculationType,
    pub floating_point_type: FloatingPointType,
    pub floating_point_model: FloatingPointModel,
    pub rbf_solver_count: u16,
    pub ml_operation_count: u16,
    pub psd_count: u16,
    pub blendshape_channel_count: u16,
    pub animated_map_count: u16,
    pub joint_count: u16,
    pub joint_delta_value_count: u32,
}

impl Stats {
    pub(crate) fn from_sys(s: &openriglogic_sys::OrlStats) -> Self {
        Self {
            calculation_type: CalculationType::from_u8(s.calculation_type),
            floating_point_type: FloatingPointType::from_u8(s.floating_point_type),
            floating_point_model: FloatingPointModel::from_u8(s.floating_point_model),
            rbf_solver_count: s.rbf_solver_count,
            ml_operation_count: s.ml_operation_count,
            psd_count: s.psd_count,
            blendshape_channel_count: s.blendshape_channel_count,
            animated_map_count: s.animated_map_count,
            joint_count: s.joint_count,
            joint_delta_value_count: s.joint_delta_value_count,
        }
    }
}

/// Returns the version string of the linked OpenRigLogic C++ library (e.g. `"13.5.2"`).
pub fn version() -> &'static str {
    unsafe { sv_to_str(openriglogic_sys::orl_version_string()) }
}

pub(crate) fn last_error(fallback: &str) -> Error {
    let msg = unsafe { sv_to_str(openriglogic_sys::orl_last_error()) };
    if msg.is_empty() {
        Error::OpenRigLogic(fallback.to_string())
    } else {
        Error::OpenRigLogic(msg.to_string())
    }
}

pub(crate) unsafe fn sv_to_str<'a>(sv: openriglogic_sys::OrlStringView) -> &'a str {
    if sv.ptr.is_null() || sv.len == 0 {
        return "";
    }
    let bytes = slice::from_raw_parts(sv.ptr as *const u8, sv.len);
    str::from_utf8(bytes).unwrap_or("")
}

pub(crate) unsafe fn f32_slice<'a>(s: openriglogic_sys::OrlF32Slice) -> &'a [f32] {
    if s.ptr.is_null() || s.len == 0 {
        &[]
    } else {
        slice::from_raw_parts(s.ptr, s.len)
    }
}

pub(crate) unsafe fn u16_slice<'a>(s: openriglogic_sys::OrlU16Slice) -> &'a [u16] {
    if s.ptr.is_null() || s.len == 0 {
        &[]
    } else {
        slice::from_raw_parts(s.ptr, s.len)
    }
}

pub(crate) unsafe fn u32_slice<'a>(s: openriglogic_sys::OrlU32Slice) -> &'a [u32] {
    if s.ptr.is_null() || s.len == 0 {
        &[]
    } else {
        slice::from_raw_parts(s.ptr, s.len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_sample_dna_binary() -> Vec<u8> {
        let mut w = DnaWriter::to_binary_memory().expect("binary writer");
        w.set_name("SampleRig");
        w.set_archetype(Archetype::Caucasian);
        w.set_gender(Gender::Female);
        w.set_age(28);
        w.set_metadata("author", "openriglogic-rs");
        w.set_lod_count(1);
        w.set_translation_unit(TranslationUnit::Centimeters);
        w.set_rotation_unit(RotationUnit::Degrees);

        w.set_raw_control_name(0, "CTRL_expressions_jawOpen");
        w.set_raw_control_name(1, "CTRL_expressions_mouthCornerPullL");

        w.set_joint_name(0, "head");
        w.set_joint_name(1, "jaw");
        w.set_joint_indices(0, &[0, 1]);
        w.set_lod_joint_mapping(0, 0);
        w.set_joint_hierarchy(&[0, 0]);
        w.set_neutral_joint_translations(&[[0.0, 160.0, 0.0], [0.0, -5.0, 2.0]]);
        w.set_neutral_joint_rotations(&[[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]);

        w.set_mesh_name(0, "head_lod0_mesh");
        w.set_mesh_indices(0, &[0]);
        w.set_lod_mesh_mapping(0, 0);

        w.set_blendshape_channel_name(0, "head_lod0_mesh__mouthCornerPullL");
        w.set_blendshape_channel_indices(0, &[0]);
        w.set_lod_blendshape_channel_mapping(0, 0);
        w.set_mesh_blendshape_channel_mapping(0, 0, 0);

        // Behavior: raw[0] drives jaw.ty by -4.0 cm; raw[1] drives blendshape[0]
        w.set_joint_row_count(18);
        w.set_joint_column_count(2);
        w.set_joint_group_lods(0, &[1]);
        w.set_joint_group_input_indices(0, &[0]);
        w.set_joint_group_output_indices(0, &[10]);
        w.set_joint_group_values(0, &[-4.0]);
        w.set_joint_group_joint_indices(0, &[1]);

        w.set_blendshape_channel_lods(&[1]);
        w.set_blendshape_channel_input_indices(&[1]);
        w.set_blendshape_channel_output_indices(&[0]);

        // Geometry: 1 triangle with normals, UVs, blendshape target & skin weights
        w.set_vertex_positions(0, &[[0.0, 160.0, 10.0], [0.0, 150.0, 10.0], [1.0, 155.0, 10.0]]);
        w.set_vertex_uvs(0, &[[0.5, 0.5]]);
        w.set_vertex_normals(0, &[[0.0, 0.0, 1.0]]);
        w.set_vertex_layouts(0, &[(0, 0, 0), (1, 0, 0), (2, 0, 0)]);
        w.set_face_vertex_layout_indices(0, 0, &[0, 1, 2]);
        w.set_blendshape_channel_index(0, 0, 0);
        w.set_blendshape_target_deltas(0, 0, &[[2.0, 1.0, 0.0]]);
        w.set_blendshape_target_vertex_indices(0, 0, &[2]);
        w.set_max_influence_per_vertex(0, 1);
        w.set_skin_weights_values(0, 0, &[1.0]);
        w.set_skin_weights_joint_indices(0, 0, &[0]);
        w.set_skin_weights_values(0, 1, &[1.0]);
        w.set_skin_weights_joint_indices(0, 1, &[1]);

        w.finish_bytes().expect("serialize binary DNA")
    }

    #[test]
    fn version_is_non_empty() {
        assert!(!version().is_empty());
    }

    #[test]
    fn binary_and_json_roundtrip_and_riglogic_snapshot() {
        let bin_bytes = build_sample_dna_binary();
        let dna = DnaReader::from_bytes(&bin_bytes, DataLayer::All).expect("parse binary DNA");

        assert_eq!(dna.name(), "SampleRig");
        assert_eq!(dna.archetype(), Archetype::Caucasian);
        assert_eq!(dna.gender(), Gender::Female);
        assert_eq!(dna.age(), 28);
        assert_eq!(dna.metadata_value("author"), Some("openriglogic-rs"));
        assert_eq!(dna.vertex_normal_count(0), 1);
        assert_eq!(dna.vertex_normal_zs(0), &[1.0]);
        assert_eq!(dna.vertex_layout_normal_indices(0), &[0, 0, 0]);
        assert_eq!(dna.max_influence_per_vertex(0), 1);

        // Clone to JSON via DnaWriter::set_from and parse back with JSONStreamReader
        let mut jw = DnaWriter::to_json_memory(2).expect("json writer");
        jw.set_from(&dna, DataLayer::All, UnknownLayerPolicy::Preserve);
        let json_str = jw.finish_string().expect("serialize JSON DNA");
        assert!(json_str.contains("SampleRig"));

        let dna_from_json = DnaReader::from_json_bytes(json_str.as_bytes()).expect("parse JSON DNA");
        assert_eq!(dna_from_json.name(), "SampleRig");
        assert_eq!(dna_from_json.raw_control_count(), 2);

        // Build RigLogic, test dump/restore snapshot, bulk control write & stats
        let rl = RigLogic::new(&dna_from_json, &Configuration::default()).expect("create RigLogic");
        let snapshot = rl.dump().expect("dump snapshot");
        let rl_restored = RigLogic::restore(&snapshot).expect("restore snapshot");
        assert_eq!(rl_restored.lod_count(), 1);
        assert_eq!(rl_restored.joint_group_count(), 1);

        let mut inst = rl_restored.create_instance().expect("create RigInstance");
        inst.set_raw_control_values(&[0.5, 0.75]);
        assert_eq!(inst.raw_control_values(), &[0.5, 0.75]);
        inst.calculate();

        assert!((inst.joint_outputs()[10] - (-2.0)).abs() < 1e-4);
        assert!((inst.blendshape_outputs()[0] - 0.75).abs() < 1e-4);

        let stats = inst.collect_calculation_stats();
        assert_eq!(stats.joint_count, 2);
        assert_eq!(stats.blendshape_channel_count, 1);
    }

    #[test]
    fn advanced_layers_roundtrip_and_multithread_riglogic() {
        let mut w = DnaWriter::to_binary_memory().expect("binary writer");
        w.set_file_format_generation(2);
        w.set_file_format_version(6);
        w.set_name("FullLayersRig");
        w.set_lod_count(1);
        w.set_translation_unit(TranslationUnit::Centimeters);
        w.set_rotation_unit(RotationUnit::Degrees);

        // 4 raw controls (e.g. a quaternion driver) + 2 joints + 1 mesh
        for i in 0..4u16 {
            w.set_raw_control_name(i, &format!("CTRL_drv_{i}"));
        }
        w.set_joint_name(0, "root");
        w.set_joint_name(1, "twist_jnt");
        w.set_joint_indices(0, &[0, 1]);
        w.set_lod_joint_mapping(0, 0);
        w.set_joint_hierarchy(&[0, 0]);
        w.set_neutral_joint_translations(&[[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]]);
        w.set_neutral_joint_rotations(&[[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]);
        w.set_mesh_name(0, "body_lod0_mesh");
        w.set_mesh_indices(0, &[0]);
        w.set_lod_mesh_mapping(0, 0);

        // JointBehaviorMetadata
        w.set_joint_translation_representation(0, 0);
        w.set_joint_rotation_representation(1, 1);
        w.set_joint_scale_representation(1, 0);

        // TwistSwingBehavior
        w.set_twist_setup_axis(0, 1);
        w.set_twist_input_control_indices(0, &[0, 1, 2, 3]);
        w.set_twist_output_joint_indices(0, &[1]);
        w.set_twist_blend_weights(0, &[0.5]);

        // RBFBehavior
        w.set_rbf_pose_control_name(0, "RBF_pose_ctrl_0");
        w.set_rbf_pose_name(0, "pose_0");
        w.set_rbf_pose_scale(0, 1.0);
        w.set_rbf_pose_output_control_indices(0, &[0]);
        w.set_rbf_pose_output_control_weights(0, &[1.0]);
        w.set_rbf_solver_name(0, "solver_0");
        w.set_rbf_solver_raw_control_indices(0, &[0, 1, 2, 3]);
        w.set_rbf_solver_pose_indices(0, &[0]);
        w.set_rbf_solver_raw_control_values(0, &[0.0, 0.0, 0.0, 1.0]);
        w.set_rbf_solver_radius(0, 45.0);
        w.set_rbf_solver_weight_threshold(0, 0.001);
        w.set_rbf_solver_indices(0, &[0]);
        w.set_lod_rbf_solver_mapping(0, 0);

        // MachineLearnedBehavior + Ext
        w.set_ml_control_name(0, "ML_ctrl_0");
        w.set_mesh_region_name(0, 0, "region_face");
        w.set_neural_network_input_indices(0, &[0, 1]);
        w.set_neural_network_output_indices(0, &[0]);
        w.set_neural_network_layer_activation_function(0, 0, 0);
        w.set_neural_network_layer_biases(0, 0, &[0.1]);
        w.set_neural_network_layer_weights(0, 0, &[0.5, -0.5]);
        w.set_neural_network_indices(0, &[0]);
        w.set_lod_neural_network_mapping(0, 0);
        w.set_neural_network_indices_for_mesh_region(0, 0, &[0]);
        w.set_ml_operation_type(0, 0, 0, 3); // MLP
        w.set_ml_operation_parameters(0, 0, 0, &[0]);
        w.set_ml_operation_indices(0, 0, 0, &[0]);
        w.set_lod_ml_operation_mapping(0, 0, 0, 0);
        w.set_ml_joints_input_indices(&[0]);
        w.set_ml_joints_output_indices(&[0]);
        w.set_ml_joints_parameter_keys(&[0]);
        w.set_ml_joints_parameter_values(&[0]);

        let bytes = w.finish_bytes().expect("write full layers binary DNA");
        let dna = DnaReader::from_bytes(&bytes, DataLayer::All).expect("read full layers DNA");

        assert_eq!(dna.joint_rotation_representation(1), 1);
        assert_eq!(dna.twist_count(), 1);
        assert_eq!(dna.twist_setup_axis(0), 1);
        assert_eq!(dna.twist_blend_weights(0), &[0.5]);
        assert_eq!(dna.rbf_pose_count(), 1);
        assert_eq!(dna.rbf_pose_name(0), "pose_0");
        assert_eq!(dna.rbf_pose_output_control_indices(0), &[0]);
        assert_eq!(dna.rbf_pose_output_control_weights(0), &[1.0]);
        assert_eq!(dna.rbf_solver_count(), 1);
        assert_eq!(dna.rbf_solver_name(0), "solver_0");
        assert_eq!(dna.rbf_solver_indices_for_lod(0), &[0]);
        assert_eq!(dna.ml_control_count(), 1);
        assert_eq!(dna.ml_control_name(0), "ML_ctrl_0");
        assert_eq!(dna.neural_network_count(), 1);
        assert_eq!(dna.mesh_region_name(0, 0), "region_face");
        assert_eq!(dna.neural_network_layer_biases(0, 0), &[0.1]);
        assert_eq!(dna.ml_type_count(), 1);
        assert_eq!(dna.ml_operation_type(0, 0, 0), 3);
        assert_eq!(dna.ml_operation_parameters(0, 0, 0), &[0]);
        assert_eq!(dna.ml_joints_input_indices(), &[0]);
        assert_eq!(dna.ml_joints_output_indices(), &[0]);

        // Verify Send + Sync multi-threaded RigLogic evaluation
        let rl = RigLogic::new(&dna, &Configuration::default()).expect("create RigLogic");
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let rl_clone = rl.clone();
                std::thread::spawn(move || {
                    let mut inst = rl_clone.create_instance().expect("instance");
                    inst.set_raw_control_values(&[0.0, 0.0, 0.0, 1.0]);
                    inst.calculate();
                    assert_eq!(inst.lod(), 0);
                    t
                })
            })
            .collect();
        for h in handles {
            h.join().expect("thread join");
        }
    }
}
