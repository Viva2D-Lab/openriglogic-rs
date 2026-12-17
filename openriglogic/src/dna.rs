use std::ffi::CString;
use std::path::Path;
use std::ptr::NonNull;

use crate::{f32_slice, last_error, sv_to_str, u16_slice, u32_slice, Error, Result};

/// Subset of DNA data layers to load or copy.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum DataLayer {
    All = 0,
    Descriptor = 1,
    Definition = 2,
    Behavior = 3,
    Geometry = 4,
    GeometryWithoutBlendShapes = 5,
    MachineLearnedBehavior = 6,
    RbfBehavior = 7,
    JointBehaviorMetadata = 8,
    TwistSwingBehavior = 9,
}

/// How unknown DNA layers are handled during reading or copying.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum UnknownLayerPolicy {
    Preserve = 0,
    Ignore = 1,
}

/// How coordinate systems are handled while reading a DNA file.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum CoordinateSystemTransformPolicy {
    Preserve = 0,
    Transform = 1,
}

/// Configuration for loading binary DNA files with optional layer, LOD, and coordinate-system filtering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnaLoadConfig {
    pub data_layer: DataLayer,
    pub unknown_layer_policy: UnknownLayerPolicy,
    pub max_lod: u16,
    pub min_lod: u16,
    pub lods: Vec<u16>,
    pub coordinate_system_transform_policy: CoordinateSystemTransformPolicy,
    pub coordinate_system: CoordinateSystem,
    pub rotation_sequence: u8,
    pub rotation_sign: [u8; 3],
    pub face_winding_order: FaceWindingOrder,
}

impl Default for DnaLoadConfig {
    fn default() -> Self {
        Self {
            data_layer: DataLayer::All,
            unknown_layer_policy: UnknownLayerPolicy::Preserve,
            max_lod: 0,
            min_lod: u16::MAX,
            lods: Vec::new(),
            coordinate_system_transform_policy: CoordinateSystemTransformPolicy::Preserve,
            coordinate_system: CoordinateSystem {
                x_axis: 0,
                y_axis: 2,
                z_axis: 4,
            },
            rotation_sequence: 0,
            rotation_sign: [0, 0, 0],
            face_winding_order: FaceWindingOrder::Ccw,
        }
    }
}

impl DnaLoadConfig {
    pub fn with_layer(layer: DataLayer) -> Self {
        Self {
            data_layer: layer,
            ..Self::default()
        }
    }

    pub(crate) fn to_sys(&self) -> openriglogic_sys::OrlDnaLoadConfig {
        openriglogic_sys::OrlDnaLoadConfig {
            data_layer: self.data_layer as u8,
            unknown_layer_policy: self.unknown_layer_policy as u8,
            max_lod: self.max_lod,
            min_lod: self.min_lod,
            lods_ptr: if self.lods.is_empty() {
                std::ptr::null()
            } else {
                self.lods.as_ptr()
            },
            lods_len: self.lods.len(),
            coordinate_system_transform_policy: self.coordinate_system_transform_policy as u8,
            coordinate_system: openriglogic_sys::OrlCoordinateSystem {
                x_axis: self.coordinate_system.x_axis,
                y_axis: self.coordinate_system.y_axis,
                z_axis: self.coordinate_system.z_axis,
            },
            rotation_sequence: self.rotation_sequence,
            rotation_sign: openriglogic_sys::OrlRotationSign {
                x: self.rotation_sign[0],
                y: self.rotation_sign[1],
                z: self.rotation_sign[2],
            },
            face_winding_order: self.face_winding_order as u8,
        }
    }
}

/// Character archetype metadata.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum Archetype {
    Asian = 0,
    Black = 1,
    Caucasian = 2,
    Hispanic = 3,
    Alien = 4,
    Other = 5,
}

impl Archetype {
    pub(crate) fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Asian,
            1 => Self::Black,
            2 => Self::Caucasian,
            3 => Self::Hispanic,
            4 => Self::Alien,
            _ => Self::Other,
        }
    }
}

/// Character gender metadata.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum Gender {
    Male = 0,
    Female = 1,
    Other = 2,
}

impl Gender {
    pub(crate) fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Male,
            1 => Self::Female,
            _ => Self::Other,
        }
    }
}

/// Linear translation unit stored in the DNA file.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum TranslationUnit {
    Centimeters = 0,
    Meters = 1,
}

impl TranslationUnit {
    pub fn to_meters_scale(self) -> f32 {
        match self {
            Self::Centimeters => 0.01,
            Self::Meters => 1.0,
        }
    }
}

/// Angular rotation unit stored in the DNA file.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum RotationUnit {
    Degrees = 0,
    Radians = 1,
}

/// Face vertex winding order.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum FaceWindingOrder {
    Ccw = 0,
    Cw = 1,
}

/// DNA axis convention metadata.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct CoordinateSystem {
    pub x_axis: u8,
    pub y_axis: u8,
    pub z_axis: u8,
}

/// Association between a mesh index and a blendshape channel index.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MeshBlendShapeChannelMapping {
    pub mesh_index: u16,
    pub blendshape_channel_index: u16,
}

/// Owned reader over a parsed MetaHuman `.dna` file (Binary or JSON).
pub struct DnaReader {
    ptr: NonNull<openriglogic_sys::OrlDnaReader>,
}

// DnaReader is immutable after construction and only exposes const queries.
unsafe impl Send for DnaReader {}
unsafe impl Sync for DnaReader {}

impl DnaReader {
    /// Load and parse a binary `.dna` file from disk using a simple [`DataLayer`].
    pub fn from_file(path: impl AsRef<Path>, layer: DataLayer) -> Result<Self> {
        Self::from_file_with_config(path, &DnaLoadConfig::with_layer(layer))
    }

    /// Load and parse a binary `.dna` file with full [`DnaLoadConfig`] filtering.
    pub fn from_file_with_config(path: impl AsRef<Path>, config: &DnaLoadConfig) -> Result<Self> {
        let s = path
            .as_ref()
            .to_str()
            .ok_or_else(|| Error::InvalidPath("non-UTF-8 path".to_string()))?;
        let c_path =
            CString::new(s).map_err(|_| Error::InvalidPath("interior NUL byte".to_string()))?;
        let sys_cfg = config.to_sys();
        let ptr =
            unsafe { openriglogic_sys::orl_dna_reader_from_file(c_path.as_ptr(), &sys_cfg) };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to load DNA file"))
    }

    /// Parse a binary `.dna` payload from memory using a simple [`DataLayer`].
    pub fn from_bytes(bytes: &[u8], layer: DataLayer) -> Result<Self> {
        Self::from_bytes_with_config(bytes, &DnaLoadConfig::with_layer(layer))
    }

    /// Parse a binary `.dna` payload from memory with full [`DnaLoadConfig`] filtering.
    pub fn from_bytes_with_config(bytes: &[u8], config: &DnaLoadConfig) -> Result<Self> {
        let sys_cfg = config.to_sys();
        let ptr = unsafe {
            openriglogic_sys::orl_dna_reader_from_bytes(bytes.as_ptr(), bytes.len(), &sys_cfg)
        };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to parse DNA bytes"))
    }

    /// Load and parse a JSON-formatted DNA file from disk.
    pub fn from_json_file(path: impl AsRef<Path>) -> Result<Self> {
        let s = path
            .as_ref()
            .to_str()
            .ok_or_else(|| Error::InvalidPath("non-UTF-8 path".to_string()))?;
        let c_path =
            CString::new(s).map_err(|_| Error::InvalidPath("interior NUL byte".to_string()))?;
        let ptr = unsafe { openriglogic_sys::orl_dna_reader_from_json_file(c_path.as_ptr()) };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to load JSON DNA file"))
    }

    /// Parse a JSON-formatted DNA string/bytes from memory.
    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self> {
        let ptr =
            unsafe { openriglogic_sys::orl_dna_reader_from_json_bytes(bytes.as_ptr(), bytes.len()) };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to parse JSON DNA bytes"))
    }

    pub(crate) fn as_ptr(&self) -> *const openriglogic_sys::OrlDnaReader {
        self.ptr.as_ptr()
    }

    // --- Header & Descriptor ---

    pub fn file_format_generation(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_file_format_generation(self.as_ptr()) }
    }

    pub fn file_format_version(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_file_format_version(self.as_ptr()) }
    }

    pub fn name(&self) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_name(self.as_ptr())) }
    }

    pub fn archetype(&self) -> Archetype {
        Archetype::from_u8(unsafe { openriglogic_sys::orl_dna_get_archetype(self.as_ptr()) })
    }

    pub fn gender(&self) -> Gender {
        Gender::from_u8(unsafe { openriglogic_sys::orl_dna_get_gender(self.as_ptr()) })
    }

    pub fn age(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_age(self.as_ptr()) }
    }

    pub fn metadata_count(&self) -> u32 {
        unsafe { openriglogic_sys::orl_dna_get_metadata_count(self.as_ptr()) }
    }

    pub fn metadata_key(&self, index: u32) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_metadata_key(self.as_ptr(), index)) }
    }

    pub fn metadata_value(&self, key: &str) -> Option<&str> {
        let c_key = CString::new(key).ok()?;
        let sv = unsafe { openriglogic_sys::orl_dna_get_metadata_value(self.as_ptr(), c_key.as_ptr()) };
        if sv.ptr.is_null() {
            None
        } else {
            Some(unsafe { sv_to_str(sv) })
        }
    }

    pub fn lod_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_lod_count(self.as_ptr()) }
    }

    pub fn db_max_lod(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_db_max_lod(self.as_ptr()) }
    }

    pub fn db_complexity(&self) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_db_complexity(self.as_ptr())) }
    }

    pub fn db_name(&self) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_db_name(self.as_ptr())) }
    }

    pub fn translation_unit(&self) -> TranslationUnit {
        match unsafe { openriglogic_sys::orl_dna_get_translation_unit(self.as_ptr()) } {
            1 => TranslationUnit::Meters,
            _ => TranslationUnit::Centimeters,
        }
    }

    pub fn rotation_unit(&self) -> RotationUnit {
        match unsafe { openriglogic_sys::orl_dna_get_rotation_unit(self.as_ptr()) } {
            1 => RotationUnit::Radians,
            _ => RotationUnit::Degrees,
        }
    }

    pub fn coordinate_system(&self) -> CoordinateSystem {
        let cs = unsafe { openriglogic_sys::orl_dna_get_coordinate_system(self.as_ptr()) };
        CoordinateSystem {
            x_axis: cs.x_axis,
            y_axis: cs.y_axis,
            z_axis: cs.z_axis,
        }
    }

    pub fn rotation_sequence(&self) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_rotation_sequence(self.as_ptr()) }
    }

    pub fn rotation_sign(&self) -> [u8; 3] {
        let rs = unsafe { openriglogic_sys::orl_dna_get_rotation_sign(self.as_ptr()) };
        [rs.x, rs.y, rs.z]
    }

    pub fn face_winding_order(&self) -> FaceWindingOrder {
        match unsafe { openriglogic_sys::orl_dna_get_face_winding_order(self.as_ptr()) } {
            1 => FaceWindingOrder::Cw,
            _ => FaceWindingOrder::Ccw,
        }
    }

    // --- Definition ---

    pub fn gui_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_gui_control_count(self.as_ptr()) }
    }

    pub fn gui_control_name(&self, index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_gui_control_name(self.as_ptr(), index)) }
    }

    pub fn raw_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_raw_control_count(self.as_ptr()) }
    }

    pub fn raw_control_name(&self, index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_raw_control_name(self.as_ptr(), index)) }
    }

    pub fn raw_control_names(&self) -> Vec<&str> {
        (0..self.raw_control_count())
            .map(|i| self.raw_control_name(i))
            .collect()
    }

    pub fn joint_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_joint_count(self.as_ptr()) }
    }

    pub fn joint_name(&self, index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_joint_name(self.as_ptr(), index)) }
    }

    pub fn joint_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_joint_indices_for_lod(self.as_ptr(), lod)) }
    }

    pub fn joint_parent_index(&self, index: u16) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_joint_parent_index(self.as_ptr(), index) }
    }

    pub fn neutral_joint_translation(&self, index: u16) -> [f32; 3] {
        let v = unsafe { openriglogic_sys::orl_dna_get_neutral_joint_translation(self.as_ptr(), index) };
        [v.x, v.y, v.z]
    }

    pub fn neutral_joint_rotation(&self, index: u16) -> [f32; 3] {
        let v = unsafe { openriglogic_sys::orl_dna_get_neutral_joint_rotation(self.as_ptr(), index) };
        [v.x, v.y, v.z]
    }

    pub fn blendshape_channel_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_blendshape_channel_count(self.as_ptr()) }
    }

    pub fn blendshape_channel_name(&self, index: u16) -> &str {
        unsafe {
            sv_to_str(openriglogic_sys::orl_dna_get_blendshape_channel_name(
                self.as_ptr(),
                index,
            ))
        }
    }

    pub fn blendshape_channel_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_blendshape_channel_indices_for_lod(
                self.as_ptr(),
                lod,
            ))
        }
    }

    pub fn animated_map_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_animated_map_count(self.as_ptr()) }
    }

    pub fn animated_map_name(&self, index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_animated_map_name(self.as_ptr(), index)) }
    }

    pub fn animated_map_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_animated_map_indices_for_lod(
                self.as_ptr(),
                lod,
            ))
        }
    }

    pub fn mesh_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_mesh_count(self.as_ptr()) }
    }

    pub fn mesh_name(&self, index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_mesh_name(self.as_ptr(), index)) }
    }

    pub fn mesh_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_mesh_indices_for_lod(self.as_ptr(), lod)) }
    }

    pub fn mesh_blendshape_channel_mapping_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_mesh_blendshape_channel_mapping_count(self.as_ptr()) }
    }

    pub fn mesh_blendshape_channel_mapping(&self, index: u16) -> MeshBlendShapeChannelMapping {
        let m = unsafe {
            openriglogic_sys::orl_dna_get_mesh_blendshape_channel_mapping(self.as_ptr(), index)
        };
        MeshBlendShapeChannelMapping {
            mesh_index: m.mesh_index,
            blendshape_channel_index: m.blendshape_channel_index,
        }
    }

    pub fn mesh_blendshape_channel_mapping_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(
                openriglogic_sys::orl_dna_get_mesh_blendshape_channel_mapping_indices_for_lod(
                    self.as_ptr(),
                    lod,
                ),
            )
        }
    }

    // --- Behavior ---

    pub fn gui_to_raw_input_indices(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_gui_to_raw_input_indices(self.as_ptr())) }
    }
    pub fn gui_to_raw_output_indices(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_gui_to_raw_output_indices(self.as_ptr())) }
    }
    pub fn gui_to_raw_from_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_gui_to_raw_from_values(self.as_ptr())) }
    }
    pub fn gui_to_raw_to_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_gui_to_raw_to_values(self.as_ptr())) }
    }
    pub fn gui_to_raw_slope_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_gui_to_raw_slope_values(self.as_ptr())) }
    }
    pub fn gui_to_raw_cut_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_gui_to_raw_cut_values(self.as_ptr())) }
    }
    pub fn psd_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_psd_count(self.as_ptr()) }
    }
    pub fn psd_row_indices(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_psd_row_indices(self.as_ptr())) }
    }
    pub fn psd_column_indices(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_psd_column_indices(self.as_ptr())) }
    }
    pub fn psd_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_psd_values(self.as_ptr())) }
    }
    pub fn joint_row_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_joint_row_count(self.as_ptr()) }
    }
    pub fn joint_column_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_joint_column_count(self.as_ptr()) }
    }
    pub fn joint_variable_attribute_indices(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_joint_variable_attribute_indices(
                self.as_ptr(),
                lod,
            ))
        }
    }
    pub fn joint_group_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_joint_group_count(self.as_ptr()) }
    }
    pub fn joint_group_lods(&self, group_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_joint_group_lods(
                self.as_ptr(),
                group_index,
            ))
        }
    }
    pub fn joint_group_input_indices(&self, group_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_joint_group_input_indices(
                self.as_ptr(),
                group_index,
            ))
        }
    }
    pub fn joint_group_output_indices(&self, group_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_joint_group_output_indices(
                self.as_ptr(),
                group_index,
            ))
        }
    }
    pub fn joint_group_values(&self, group_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_joint_group_values(
                self.as_ptr(),
                group_index,
            ))
        }
    }
    pub fn joint_group_joint_indices(&self, group_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_joint_group_joint_indices(
                self.as_ptr(),
                group_index,
            ))
        }
    }
    pub fn blendshape_channel_lods(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_blendshape_channel_lods(self.as_ptr())) }
    }
    pub fn blendshape_channel_input_indices(&self) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_blendshape_channel_input_indices(
                self.as_ptr(),
            ))
        }
    }
    pub fn blendshape_channel_output_indices(&self) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_blendshape_channel_output_indices(
                self.as_ptr(),
            ))
        }
    }
    pub fn animated_map_lods(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_animated_map_lods(self.as_ptr())) }
    }
    pub fn animated_map_input_indices(&self) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_animated_map_input_indices(
                self.as_ptr(),
            ))
        }
    }
    pub fn animated_map_output_indices(&self) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_animated_map_output_indices(
                self.as_ptr(),
            ))
        }
    }
    pub fn animated_map_from_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_animated_map_from_values(self.as_ptr())) }
    }
    pub fn animated_map_to_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_animated_map_to_values(self.as_ptr())) }
    }
    pub fn animated_map_slope_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_animated_map_slope_values(self.as_ptr())) }
    }
    pub fn animated_map_cut_values(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_animated_map_cut_values(self.as_ptr())) }
    }

    // --- Geometry ---

    pub fn vertex_position_count(&self, mesh_index: u16) -> u32 {
        unsafe { openriglogic_sys::orl_dna_get_vertex_position_count(self.as_ptr(), mesh_index) }
    }
    pub fn vertex_position_xs(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_position_xs(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_position_ys(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_position_ys(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_position_zs(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_position_zs(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_uv_count(&self, mesh_index: u16) -> u32 {
        unsafe { openriglogic_sys::orl_dna_get_vertex_uv_count(self.as_ptr(), mesh_index) }
    }
    pub fn vertex_uv_us(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_uv_us(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_uv_vs(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_uv_vs(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_normal_count(&self, mesh_index: u16) -> u32 {
        unsafe { openriglogic_sys::orl_dna_get_vertex_normal_count(self.as_ptr(), mesh_index) }
    }
    pub fn vertex_normal_xs(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_normal_xs(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_normal_ys(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_normal_ys(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_normal_zs(&self, mesh_index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_vertex_normal_zs(self.as_ptr(), mesh_index)) }
    }
    pub fn vertex_layout_count(&self, mesh_index: u16) -> u32 {
        unsafe { openriglogic_sys::orl_dna_get_vertex_layout_count(self.as_ptr(), mesh_index) }
    }
    pub fn vertex_layout_position_indices(&self, mesh_index: u16) -> &[u32] {
        unsafe {
            u32_slice(openriglogic_sys::orl_dna_get_vertex_layout_position_indices(
                self.as_ptr(),
                mesh_index,
            ))
        }
    }
    pub fn vertex_layout_uv_indices(&self, mesh_index: u16) -> &[u32] {
        unsafe {
            u32_slice(openriglogic_sys::orl_dna_get_vertex_layout_uv_indices(
                self.as_ptr(),
                mesh_index,
            ))
        }
    }
    pub fn vertex_layout_normal_indices(&self, mesh_index: u16) -> &[u32] {
        unsafe {
            u32_slice(openriglogic_sys::orl_dna_get_vertex_layout_normal_indices(
                self.as_ptr(),
                mesh_index,
            ))
        }
    }
    pub fn face_count(&self, mesh_index: u16) -> u32 {
        unsafe { openriglogic_sys::orl_dna_get_face_count(self.as_ptr(), mesh_index) }
    }
    pub fn face_vertex_layout_indices(&self, mesh_index: u16, face_index: u32) -> &[u32] {
        unsafe {
            u32_slice(openriglogic_sys::orl_dna_get_face_vertex_layout_indices(
                self.as_ptr(),
                mesh_index,
                face_index,
            ))
        }
    }
    pub fn max_influence_per_vertex(&self, mesh_index: u16) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_max_influence_per_vertex(self.as_ptr(), mesh_index) }
    }
    pub fn skin_weights_count(&self, mesh_index: u16) -> u32 {
        unsafe { openriglogic_sys::orl_dna_get_skin_weights_count(self.as_ptr(), mesh_index) }
    }
    pub fn skin_weights_values(&self, mesh_index: u16, vertex_index: u32) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_skin_weights_values(
                self.as_ptr(),
                mesh_index,
                vertex_index,
            ))
        }
    }
    pub fn skin_weights_joint_indices(&self, mesh_index: u16, vertex_index: u32) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_skin_weights_joint_indices(
                self.as_ptr(),
                mesh_index,
                vertex_index,
            ))
        }
    }
    pub fn blendshape_target_count(&self, mesh_index: u16) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_blendshape_target_count(self.as_ptr(), mesh_index) }
    }
    pub fn blendshape_channel_index(&self, mesh_index: u16, target_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_dna_get_blendshape_channel_index(
                self.as_ptr(),
                mesh_index,
                target_index,
            )
        }
    }
    pub fn blendshape_target_vertex_indices(&self, mesh_index: u16, target_index: u16) -> &[u32] {
        unsafe {
            u32_slice(openriglogic_sys::orl_dna_get_blendshape_target_vertex_indices(
                self.as_ptr(),
                mesh_index,
                target_index,
            ))
        }
    }
    pub fn blendshape_target_delta_xs(&self, mesh_index: u16, target_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_blendshape_target_delta_xs(
                self.as_ptr(),
                mesh_index,
                target_index,
            ))
        }
    }
    pub fn blendshape_target_delta_ys(&self, mesh_index: u16, target_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_blendshape_target_delta_ys(
                self.as_ptr(),
                mesh_index,
                target_index,
            ))
        }
    }
    pub fn blendshape_target_delta_zs(&self, mesh_index: u16, target_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_blendshape_target_delta_zs(
                self.as_ptr(),
                mesh_index,
                target_index,
            ))
        }
    }

    // --- JointBehaviorMetadata ---

    pub fn joint_translation_representation(&self, joint_index: u16) -> u8 {
        unsafe {
            openriglogic_sys::orl_dna_get_joint_translation_representation(
                self.as_ptr(),
                joint_index,
            )
        }
    }
    pub fn joint_rotation_representation(&self, joint_index: u16) -> u8 {
        unsafe {
            openriglogic_sys::orl_dna_get_joint_rotation_representation(self.as_ptr(), joint_index)
        }
    }
    pub fn joint_scale_representation(&self, joint_index: u16) -> u8 {
        unsafe {
            openriglogic_sys::orl_dna_get_joint_scale_representation(self.as_ptr(), joint_index)
        }
    }

    // --- TwistSwingBehavior ---

    pub fn twist_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_twist_count(self.as_ptr()) }
    }
    pub fn twist_setup_axis(&self, index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_twist_setup_axis(self.as_ptr(), index) }
    }
    pub fn twist_input_control_indices(&self, index: u16) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_twist_input_control_indices(self.as_ptr(), index)) }
    }
    pub fn twist_output_joint_indices(&self, index: u16) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_twist_output_joint_indices(self.as_ptr(), index)) }
    }
    pub fn twist_blend_weights(&self, index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_twist_blend_weights(self.as_ptr(), index)) }
    }
    pub fn swing_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_swing_count(self.as_ptr()) }
    }
    pub fn swing_setup_axis(&self, index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_swing_setup_axis(self.as_ptr(), index) }
    }
    pub fn swing_input_control_indices(&self, index: u16) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_swing_input_control_indices(self.as_ptr(), index)) }
    }
    pub fn swing_output_joint_indices(&self, index: u16) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_swing_output_joint_indices(self.as_ptr(), index)) }
    }
    pub fn swing_blend_weights(&self, index: u16) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_dna_get_swing_blend_weights(self.as_ptr(), index)) }
    }

    // --- RBFBehavior ---

    pub fn rbf_pose_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_pose_count(self.as_ptr()) }
    }
    pub fn rbf_pose_name(&self, pose_index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_rbf_pose_name(self.as_ptr(), pose_index)) }
    }
    pub fn rbf_pose_scale(&self, pose_index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_pose_scale(self.as_ptr(), pose_index) }
    }
    pub fn rbf_pose_joint_output_indices(&self, pose_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_rbf_pose_joint_output_indices(
                self.as_ptr(),
                pose_index,
            ))
        }
    }
    pub fn rbf_pose_blendshape_channel_output_indices(&self, pose_index: u16) -> &[u16] {
        unsafe {
            u16_slice(
                openriglogic_sys::orl_dna_get_rbf_pose_blendshape_channel_output_indices(
                    self.as_ptr(),
                    pose_index,
                ),
            )
        }
    }
    pub fn rbf_pose_animated_map_output_indices(&self, pose_index: u16) -> &[u16] {
        unsafe {
            u16_slice(
                openriglogic_sys::orl_dna_get_rbf_pose_animated_map_output_indices(
                    self.as_ptr(),
                    pose_index,
                ),
            )
        }
    }
    pub fn rbf_pose_joint_output_values(&self, pose_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_rbf_pose_joint_output_values(
                self.as_ptr(),
                pose_index,
            ))
        }
    }
    pub fn rbf_pose_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_pose_control_count(self.as_ptr()) }
    }
    pub fn rbf_pose_control_name(&self, index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_rbf_pose_control_name(self.as_ptr(), index)) }
    }
    pub fn rbf_pose_input_control_indices(&self, pose_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_rbf_pose_input_control_indices(
                self.as_ptr(),
                pose_index,
            ))
        }
    }
    pub fn rbf_pose_output_control_indices(&self, pose_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_rbf_pose_output_control_indices(
                self.as_ptr(),
                pose_index,
            ))
        }
    }
    pub fn rbf_pose_output_control_weights(&self, pose_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_rbf_pose_output_control_weights(
                self.as_ptr(),
                pose_index,
            ))
        }
    }
    pub fn rbf_solver_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_count(self.as_ptr()) }
    }
    pub fn rbf_solver_index_list_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_index_list_count(self.as_ptr()) }
    }
    pub fn rbf_solver_name(&self, solver_index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_rbf_solver_name(self.as_ptr(), solver_index)) }
    }
    pub fn rbf_solver_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_rbf_solver_indices_for_lod(self.as_ptr(), lod)) }
    }
    pub fn rbf_solver_raw_control_indices(&self, solver_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_rbf_solver_raw_control_indices(
                self.as_ptr(),
                solver_index,
            ))
        }
    }
    pub fn rbf_solver_pose_indices(&self, solver_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_rbf_solver_pose_indices(
                self.as_ptr(),
                solver_index,
            ))
        }
    }
    pub fn rbf_solver_raw_control_values(&self, solver_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_rbf_solver_raw_control_values(
                self.as_ptr(),
                solver_index,
            ))
        }
    }
    pub fn rbf_solver_type(&self, solver_index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_type(self.as_ptr(), solver_index) }
    }
    pub fn rbf_solver_radius(&self, solver_index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_radius(self.as_ptr(), solver_index) }
    }
    pub fn rbf_solver_automatic_radius(&self, solver_index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_automatic_radius(self.as_ptr(), solver_index) }
    }
    pub fn rbf_solver_weight_threshold(&self, solver_index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_weight_threshold(self.as_ptr(), solver_index) }
    }
    pub fn rbf_solver_distance_method(&self, solver_index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_distance_method(self.as_ptr(), solver_index) }
    }
    pub fn rbf_solver_normalize_method(&self, solver_index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_normalize_method(self.as_ptr(), solver_index) }
    }
    pub fn rbf_solver_function_type(&self, solver_index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_function_type(self.as_ptr(), solver_index) }
    }
    pub fn rbf_solver_twist_axis(&self, solver_index: u16) -> u8 {
        unsafe { openriglogic_sys::orl_dna_get_rbf_solver_twist_axis(self.as_ptr(), solver_index) }
    }

    // --- MachineLearnedBehavior ---

    pub fn ml_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_ml_control_count(self.as_ptr()) }
    }
    pub fn ml_control_name(&self, index: u16) -> &str {
        unsafe { sv_to_str(openriglogic_sys::orl_dna_get_ml_control_name(self.as_ptr(), index)) }
    }
    pub fn neural_network_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_neural_network_count(self.as_ptr()) }
    }
    pub fn neural_network_index_list_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_neural_network_index_list_count(self.as_ptr()) }
    }
    pub fn neural_network_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_neural_network_indices_for_lod(
                self.as_ptr(),
                lod,
            ))
        }
    }
    pub fn mesh_region_count(&self, mesh_index: u16) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_mesh_region_count(self.as_ptr(), mesh_index) }
    }
    pub fn mesh_region_name(&self, mesh_index: u16, region_index: u16) -> &str {
        unsafe {
            sv_to_str(openriglogic_sys::orl_dna_get_mesh_region_name(
                self.as_ptr(),
                mesh_index,
                region_index,
            ))
        }
    }
    pub fn neural_network_indices_for_mesh_region(
        &self,
        mesh_index: u16,
        region_index: u16,
    ) -> &[u16] {
        unsafe {
            u16_slice(
                openriglogic_sys::orl_dna_get_neural_network_indices_for_mesh_region(
                    self.as_ptr(),
                    mesh_index,
                    region_index,
                ),
            )
        }
    }
    pub fn neural_network_input_indices(&self, net_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_neural_network_input_indices(
                self.as_ptr(),
                net_index,
            ))
        }
    }
    pub fn neural_network_output_indices(&self, net_index: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_neural_network_output_indices(
                self.as_ptr(),
                net_index,
            ))
        }
    }
    pub fn neural_network_layer_count(&self, net_index: u16) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_neural_network_layer_count(self.as_ptr(), net_index) }
    }
    pub fn neural_network_layer_activation_function(&self, net_index: u16, layer_index: u16) -> u8 {
        unsafe {
            openriglogic_sys::orl_dna_get_neural_network_layer_activation_function(
                self.as_ptr(),
                net_index,
                layer_index,
            )
        }
    }
    pub fn neural_network_layer_activation_params(
        &self,
        net_index: u16,
        layer_index: u16,
    ) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_neural_network_layer_activation_params(
                self.as_ptr(),
                net_index,
                layer_index,
            ))
        }
    }
    pub fn neural_network_layer_biases(&self, net_index: u16, layer_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_neural_network_layer_biases(
                self.as_ptr(),
                net_index,
                layer_index,
            ))
        }
    }
    pub fn neural_network_layer_weights(&self, net_index: u16, layer_index: u16) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_dna_get_neural_network_layer_weights(
                self.as_ptr(),
                net_index,
                layer_index,
            ))
        }
    }

    // --- MachineLearnedBehaviorExt ---

    pub fn ml_type_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_ml_type_count(self.as_ptr()) }
    }
    pub fn ml_operation_set_count(&self, ml_type_index: u16) -> u16 {
        unsafe { openriglogic_sys::orl_dna_get_ml_operation_set_count(self.as_ptr(), ml_type_index) }
    }
    pub fn ml_operation_count(&self, ml_type_index: u16, ml_op_set_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_dna_get_ml_operation_count(
                self.as_ptr(),
                ml_type_index,
                ml_op_set_index,
            )
        }
    }
    pub fn ml_operation_type(
        &self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> u8 {
        unsafe {
            openriglogic_sys::orl_dna_get_ml_operation_type(
                self.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
            )
        }
    }
    pub fn ml_operation_parameters(
        &self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> &[u32] {
        unsafe {
            u32_slice(openriglogic_sys::orl_dna_get_ml_operation_parameters(
                self.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
            ))
        }
    }
    pub fn ml_operation_dep_op_set_indices(
        &self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_ml_operation_dep_op_set_indices(
                self.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
            ))
        }
    }
    pub fn ml_operation_dep_op_indices(
        &self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_ml_operation_dep_op_indices(
                self.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
            ))
        }
    }
    pub fn ml_operation_index_list_count(&self, ml_type_index: u16, ml_op_set_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_dna_get_ml_operation_index_list_count(
                self.as_ptr(),
                ml_type_index,
                ml_op_set_index,
            )
        }
    }
    pub fn ml_operation_indices_for_lod(
        &self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        lod: u16,
    ) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_dna_get_ml_operation_indices_for_lod(
                self.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                lod,
            ))
        }
    }
    pub fn ml_joints_input_indices(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_ml_joints_input_indices(self.as_ptr())) }
    }
    pub fn ml_joints_output_indices(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_ml_joints_output_indices(self.as_ptr())) }
    }
    pub fn ml_joints_parameter_keys(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_ml_joints_parameter_keys(self.as_ptr())) }
    }
    pub fn ml_joints_parameter_values(&self) -> &[u16] {
        unsafe { u16_slice(openriglogic_sys::orl_dna_get_ml_joints_parameter_values(self.as_ptr())) }
    }
}

impl Drop for DnaReader {
    fn drop(&mut self) {
        unsafe { openriglogic_sys::orl_dna_reader_destroy(self.ptr.as_ptr()) }
    }
}
