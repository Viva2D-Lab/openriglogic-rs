//! Raw FFI bindings to Epic Games' OpenRigLogic and DNA libraries.

#![allow(non_camel_case_types)]

use std::ffi::c_char;

#[repr(C)]
pub struct OrlDnaReader {
    _private: [u8; 0],
}

#[repr(C)]
pub struct OrlDnaWriter {
    _private: [u8; 0],
}

#[repr(C)]
pub struct OrlRigLogic {
    _private: [u8; 0],
}

#[repr(C)]
pub struct OrlRigInstance {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OrlStringView {
    pub ptr: *const c_char,
    pub len: usize,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OrlF32Slice {
    pub ptr: *const f32,
    pub len: usize,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OrlU16Slice {
    pub ptr: *const u16,
    pub len: usize,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OrlU32Slice {
    pub ptr: *const u32,
    pub len: usize,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct OrlVec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct OrlTexCoord {
    pub u: f32,
    pub v: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct OrlVertexLayout {
    pub position: u32,
    pub texture_coordinate: u32,
    pub normal: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct OrlMeshBlendShapeChannelMapping {
    pub mesh_index: u16,
    pub blendshape_channel_index: u16,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct OrlCoordinateSystem {
    pub x_axis: u8,
    pub y_axis: u8,
    pub z_axis: u8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct OrlRotationSign {
    pub x: u8,
    pub y: u8,
    pub z: u8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OrlDnaLoadConfig {
    pub data_layer: u8,
    pub unknown_layer_policy: u8,
    pub max_lod: u16,
    pub min_lod: u16,
    pub lods_ptr: *const u16,
    pub lods_len: usize,
    pub coordinate_system_transform_policy: u8,
    pub coordinate_system: OrlCoordinateSystem,
    pub rotation_sequence: u8,
    pub rotation_sign: OrlRotationSign,
    pub face_winding_order: u8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OrlConfig {
    pub calculation_type: u8,
    pub floating_point_type: u8,
    pub floating_point_model: u8,
    pub rotation_type: u8,
    pub load_joints: u8,
    pub load_blendshapes: u8,
    pub load_animated_maps: u8,
    pub load_ml_behavior: u8,
    pub load_rbf_behavior: u8,
    pub load_twist_swing_behavior: u8,
    pub translation_pruning_threshold: f32,
    pub rotation_pruning_threshold: f32,
    pub scale_pruning_threshold: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct OrlStats {
    pub calculation_type: u8,
    pub floating_point_type: u8,
    pub floating_point_model: u8,
    pub rbf_solver_count: u16,
    pub ml_operation_count: u16,
    pub psd_count: u16,
    pub blendshape_channel_count: u16,
    pub animated_map_count: u16,
    pub joint_count: u16,
    pub joint_delta_value_count: u32,
}

extern "C" {
    pub fn orl_last_error() -> OrlStringView;
    pub fn orl_version_string() -> OrlStringView;
    pub fn orl_free_bytes(buf: *mut u8);

    // DNA Reader
    pub fn orl_dna_reader_from_file(
        path: *const c_char,
        config: *const OrlDnaLoadConfig,
    ) -> *mut OrlDnaReader;
    pub fn orl_dna_reader_from_bytes(
        data: *const u8,
        len: usize,
        config: *const OrlDnaLoadConfig,
    ) -> *mut OrlDnaReader;
    pub fn orl_dna_reader_from_json_file(path: *const c_char) -> *mut OrlDnaReader;
    pub fn orl_dna_reader_from_json_bytes(data: *const u8, len: usize) -> *mut OrlDnaReader;
    pub fn orl_dna_reader_destroy(reader: *mut OrlDnaReader);

    // Header & Descriptor
    pub fn orl_dna_get_file_format_generation(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_file_format_version(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_name(reader: *const OrlDnaReader) -> OrlStringView;
    pub fn orl_dna_get_archetype(reader: *const OrlDnaReader) -> u8;
    pub fn orl_dna_get_gender(reader: *const OrlDnaReader) -> u8;
    pub fn orl_dna_get_age(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_metadata_count(reader: *const OrlDnaReader) -> u32;
    pub fn orl_dna_get_metadata_key(reader: *const OrlDnaReader, index: u32) -> OrlStringView;
    pub fn orl_dna_get_metadata_value(
        reader: *const OrlDnaReader,
        key: *const c_char,
    ) -> OrlStringView;
    pub fn orl_dna_get_lod_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_db_max_lod(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_db_complexity(reader: *const OrlDnaReader) -> OrlStringView;
    pub fn orl_dna_get_db_name(reader: *const OrlDnaReader) -> OrlStringView;
    pub fn orl_dna_get_translation_unit(reader: *const OrlDnaReader) -> u8;
    pub fn orl_dna_get_rotation_unit(reader: *const OrlDnaReader) -> u8;
    pub fn orl_dna_get_coordinate_system(reader: *const OrlDnaReader) -> OrlCoordinateSystem;
    pub fn orl_dna_get_rotation_sequence(reader: *const OrlDnaReader) -> u8;
    pub fn orl_dna_get_rotation_sign(reader: *const OrlDnaReader) -> OrlRotationSign;
    pub fn orl_dna_get_face_winding_order(reader: *const OrlDnaReader) -> u8;

    // Definition
    pub fn orl_dna_get_gui_control_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_gui_control_name(reader: *const OrlDnaReader, index: u16) -> OrlStringView;
    pub fn orl_dna_get_raw_control_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_raw_control_name(reader: *const OrlDnaReader, index: u16) -> OrlStringView;
    pub fn orl_dna_get_joint_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_joint_name(reader: *const OrlDnaReader, index: u16) -> OrlStringView;
    pub fn orl_dna_get_joint_indices_for_lod(reader: *const OrlDnaReader, lod: u16) -> OrlU16Slice;
    pub fn orl_dna_get_joint_parent_index(reader: *const OrlDnaReader, index: u16) -> u16;
    pub fn orl_dna_get_neutral_joint_translation(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlVec3;
    pub fn orl_dna_get_neutral_joint_rotation(reader: *const OrlDnaReader, index: u16) -> OrlVec3;
    pub fn orl_dna_get_blendshape_channel_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_blendshape_channel_name(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlStringView;
    pub fn orl_dna_get_blendshape_channel_indices_for_lod(
        reader: *const OrlDnaReader,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_animated_map_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_animated_map_name(reader: *const OrlDnaReader, index: u16) -> OrlStringView;
    pub fn orl_dna_get_animated_map_indices_for_lod(
        reader: *const OrlDnaReader,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_mesh_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_mesh_name(reader: *const OrlDnaReader, index: u16) -> OrlStringView;
    pub fn orl_dna_get_mesh_indices_for_lod(reader: *const OrlDnaReader, lod: u16) -> OrlU16Slice;
    pub fn orl_dna_get_mesh_blendshape_channel_mapping_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_mesh_blendshape_channel_mapping(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlMeshBlendShapeChannelMapping;
    pub fn orl_dna_get_mesh_blendshape_channel_mapping_indices_for_lod(
        reader: *const OrlDnaReader,
        lod: u16,
    ) -> OrlU16Slice;

    // Behavior
    pub fn orl_dna_get_gui_to_raw_input_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_gui_to_raw_output_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_gui_to_raw_from_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_gui_to_raw_to_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_gui_to_raw_slope_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_gui_to_raw_cut_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_psd_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_psd_row_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_psd_column_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_psd_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_joint_row_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_joint_column_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_joint_variable_attribute_indices(
        reader: *const OrlDnaReader,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_joint_group_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_joint_group_lods(
        reader: *const OrlDnaReader,
        group_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_joint_group_input_indices(
        reader: *const OrlDnaReader,
        group_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_joint_group_output_indices(
        reader: *const OrlDnaReader,
        group_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_joint_group_values(
        reader: *const OrlDnaReader,
        group_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_joint_group_joint_indices(
        reader: *const OrlDnaReader,
        group_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_blendshape_channel_lods(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_blendshape_channel_input_indices(
        reader: *const OrlDnaReader,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_blendshape_channel_output_indices(
        reader: *const OrlDnaReader,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_animated_map_lods(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_animated_map_input_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_animated_map_output_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_animated_map_from_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_animated_map_to_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_animated_map_slope_values(reader: *const OrlDnaReader) -> OrlF32Slice;
    pub fn orl_dna_get_animated_map_cut_values(reader: *const OrlDnaReader) -> OrlF32Slice;

    // Geometry
    pub fn orl_dna_get_vertex_position_count(reader: *const OrlDnaReader, mesh_index: u16) -> u32;
    pub fn orl_dna_get_vertex_position_xs(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_position_ys(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_position_zs(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_uv_count(reader: *const OrlDnaReader, mesh_index: u16) -> u32;
    pub fn orl_dna_get_vertex_uv_us(reader: *const OrlDnaReader, mesh_index: u16) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_uv_vs(reader: *const OrlDnaReader, mesh_index: u16) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_normal_count(reader: *const OrlDnaReader, mesh_index: u16) -> u32;
    pub fn orl_dna_get_vertex_normal_xs(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_normal_ys(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_normal_zs(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_vertex_layout_count(reader: *const OrlDnaReader, mesh_index: u16) -> u32;
    pub fn orl_dna_get_vertex_layout_position_indices(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlU32Slice;
    pub fn orl_dna_get_vertex_layout_uv_indices(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlU32Slice;
    pub fn orl_dna_get_vertex_layout_normal_indices(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> OrlU32Slice;
    pub fn orl_dna_get_face_count(reader: *const OrlDnaReader, mesh_index: u16) -> u32;
    pub fn orl_dna_get_face_vertex_layout_indices(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        face_index: u32,
    ) -> OrlU32Slice;
    pub fn orl_dna_get_max_influence_per_vertex(
        reader: *const OrlDnaReader,
        mesh_index: u16,
    ) -> u16;
    pub fn orl_dna_get_skin_weights_count(reader: *const OrlDnaReader, mesh_index: u16) -> u32;
    pub fn orl_dna_get_skin_weights_values(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        vertex_index: u32,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_skin_weights_joint_indices(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        vertex_index: u32,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_blendshape_target_count(reader: *const OrlDnaReader, mesh_index: u16)
        -> u16;
    pub fn orl_dna_get_blendshape_channel_index(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        target_index: u16,
    ) -> u16;
    pub fn orl_dna_get_blendshape_target_vertex_indices(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        target_index: u16,
    ) -> OrlU32Slice;
    pub fn orl_dna_get_blendshape_target_delta_xs(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        target_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_blendshape_target_delta_ys(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        target_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_blendshape_target_delta_zs(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        target_index: u16,
    ) -> OrlF32Slice;

    // JointBehaviorMetadata
    pub fn orl_dna_get_joint_translation_representation(
        reader: *const OrlDnaReader,
        joint_index: u16,
    ) -> u8;
    pub fn orl_dna_get_joint_rotation_representation(
        reader: *const OrlDnaReader,
        joint_index: u16,
    ) -> u8;
    pub fn orl_dna_get_joint_scale_representation(
        reader: *const OrlDnaReader,
        joint_index: u16,
    ) -> u8;

    // TwistSwingBehavior
    pub fn orl_dna_get_twist_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_twist_setup_axis(reader: *const OrlDnaReader, index: u16) -> u8;
    pub fn orl_dna_get_twist_input_control_indices(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_twist_output_joint_indices(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_twist_blend_weights(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_swing_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_swing_setup_axis(reader: *const OrlDnaReader, index: u16) -> u8;
    pub fn orl_dna_get_swing_input_control_indices(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_swing_output_joint_indices(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_swing_blend_weights(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlF32Slice;

    // RBFBehavior
    pub fn orl_dna_get_rbf_pose_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_rbf_pose_name(reader: *const OrlDnaReader, pose_index: u16)
        -> OrlStringView;
    pub fn orl_dna_get_rbf_pose_scale(reader: *const OrlDnaReader, pose_index: u16) -> f32;
    pub fn orl_dna_get_rbf_pose_joint_output_indices(
        reader: *const OrlDnaReader,
        pose_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_pose_blendshape_channel_output_indices(
        reader: *const OrlDnaReader,
        pose_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_pose_animated_map_output_indices(
        reader: *const OrlDnaReader,
        pose_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_pose_joint_output_values(
        reader: *const OrlDnaReader,
        pose_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_rbf_pose_control_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_rbf_pose_control_name(
        reader: *const OrlDnaReader,
        index: u16,
    ) -> OrlStringView;
    pub fn orl_dna_get_rbf_pose_input_control_indices(
        reader: *const OrlDnaReader,
        pose_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_pose_output_control_indices(
        reader: *const OrlDnaReader,
        pose_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_pose_output_control_weights(
        reader: *const OrlDnaReader,
        pose_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_rbf_solver_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_rbf_solver_index_list_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_rbf_solver_name(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> OrlStringView;
    pub fn orl_dna_get_rbf_solver_indices_for_lod(
        reader: *const OrlDnaReader,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_solver_raw_control_indices(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_solver_pose_indices(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_rbf_solver_raw_control_values(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_rbf_solver_type(reader: *const OrlDnaReader, solver_index: u16) -> u8;
    pub fn orl_dna_get_rbf_solver_radius(reader: *const OrlDnaReader, solver_index: u16) -> f32;
    pub fn orl_dna_get_rbf_solver_automatic_radius(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> u8;
    pub fn orl_dna_get_rbf_solver_weight_threshold(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> f32;
    pub fn orl_dna_get_rbf_solver_distance_method(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> u8;
    pub fn orl_dna_get_rbf_solver_normalize_method(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> u8;
    pub fn orl_dna_get_rbf_solver_function_type(
        reader: *const OrlDnaReader,
        solver_index: u16,
    ) -> u8;
    pub fn orl_dna_get_rbf_solver_twist_axis(reader: *const OrlDnaReader, solver_index: u16) -> u8;

    // MachineLearnedBehavior
    pub fn orl_dna_get_ml_control_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_ml_control_name(reader: *const OrlDnaReader, index: u16) -> OrlStringView;
    pub fn orl_dna_get_neural_network_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_neural_network_index_list_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_neural_network_indices_for_lod(
        reader: *const OrlDnaReader,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_mesh_region_count(reader: *const OrlDnaReader, mesh_index: u16) -> u16;
    pub fn orl_dna_get_mesh_region_name(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        region_index: u16,
    ) -> OrlStringView;
    pub fn orl_dna_get_neural_network_indices_for_mesh_region(
        reader: *const OrlDnaReader,
        mesh_index: u16,
        region_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_neural_network_input_indices(
        reader: *const OrlDnaReader,
        net_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_neural_network_output_indices(
        reader: *const OrlDnaReader,
        net_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_neural_network_layer_count(
        reader: *const OrlDnaReader,
        net_index: u16,
    ) -> u16;
    pub fn orl_dna_get_neural_network_layer_activation_function(
        reader: *const OrlDnaReader,
        net_index: u16,
        layer_index: u16,
    ) -> u8;
    pub fn orl_dna_get_neural_network_layer_activation_params(
        reader: *const OrlDnaReader,
        net_index: u16,
        layer_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_neural_network_layer_biases(
        reader: *const OrlDnaReader,
        net_index: u16,
        layer_index: u16,
    ) -> OrlF32Slice;
    pub fn orl_dna_get_neural_network_layer_weights(
        reader: *const OrlDnaReader,
        net_index: u16,
        layer_index: u16,
    ) -> OrlF32Slice;

    // MachineLearnedBehaviorExt
    pub fn orl_dna_get_ml_type_count(reader: *const OrlDnaReader) -> u16;
    pub fn orl_dna_get_ml_operation_set_count(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
    ) -> u16;
    pub fn orl_dna_get_ml_operation_count(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
        ml_op_set_index: u16,
    ) -> u16;
    pub fn orl_dna_get_ml_operation_type(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> u8;
    pub fn orl_dna_get_ml_operation_parameters(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> OrlU32Slice;
    pub fn orl_dna_get_ml_operation_dep_op_set_indices(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_ml_operation_dep_op_indices(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_ml_operation_index_list_count(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
        ml_op_set_index: u16,
    ) -> u16;
    pub fn orl_dna_get_ml_operation_indices_for_lod(
        reader: *const OrlDnaReader,
        ml_type_index: u16,
        ml_op_set_index: u16,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_dna_get_ml_joints_input_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_ml_joints_output_indices(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_ml_joints_parameter_keys(reader: *const OrlDnaReader) -> OrlU16Slice;
    pub fn orl_dna_get_ml_joints_parameter_values(reader: *const OrlDnaReader) -> OrlU16Slice;

    // DNA Writer
    pub fn orl_dna_writer_create_binary_file(path: *const c_char) -> *mut OrlDnaWriter;
    pub fn orl_dna_writer_create_binary_memory() -> *mut OrlDnaWriter;
    pub fn orl_dna_writer_create_json_file(
        path: *const c_char,
        indent_width: u32,
    ) -> *mut OrlDnaWriter;
    pub fn orl_dna_writer_create_json_memory(indent_width: u32) -> *mut OrlDnaWriter;
    pub fn orl_dna_writer_destroy(writer: *mut OrlDnaWriter);
    pub fn orl_dna_writer_write(writer: *mut OrlDnaWriter) -> i32;
    pub fn orl_dna_writer_finish_memory(
        writer: *mut OrlDnaWriter,
        out_buf: *mut *mut u8,
        out_len: *mut usize,
    ) -> i32;
    pub fn orl_dna_writer_set_from(
        writer: *mut OrlDnaWriter,
        reader: *const OrlDnaReader,
        data_layer: u8,
        unknown_layer_policy: u8,
    );

    pub fn orl_dna_writer_set_file_format_generation(w: *mut OrlDnaWriter, generation: u16);
    pub fn orl_dna_writer_set_file_format_version(w: *mut OrlDnaWriter, version: u16);
    pub fn orl_dna_writer_set_name(w: *mut OrlDnaWriter, name: *const c_char);
    pub fn orl_dna_writer_set_archetype(w: *mut OrlDnaWriter, archetype: u8);
    pub fn orl_dna_writer_set_gender(w: *mut OrlDnaWriter, gender: u8);
    pub fn orl_dna_writer_set_age(w: *mut OrlDnaWriter, age: u16);
    pub fn orl_dna_writer_clear_metadata(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_metadata(
        w: *mut OrlDnaWriter,
        key: *const c_char,
        value: *const c_char,
    );
    pub fn orl_dna_writer_set_translation_unit(w: *mut OrlDnaWriter, unit: u8);
    pub fn orl_dna_writer_set_rotation_unit(w: *mut OrlDnaWriter, unit: u8);
    pub fn orl_dna_writer_set_coordinate_system(w: *mut OrlDnaWriter, cs: OrlCoordinateSystem);
    pub fn orl_dna_writer_set_lod_count(w: *mut OrlDnaWriter, lod_count: u16);
    pub fn orl_dna_writer_set_db_max_lod(w: *mut OrlDnaWriter, lod: u16);
    pub fn orl_dna_writer_set_db_complexity(w: *mut OrlDnaWriter, complexity: *const c_char);
    pub fn orl_dna_writer_set_db_name(w: *mut OrlDnaWriter, name: *const c_char);

    pub fn orl_dna_writer_set_gui_control_name(
        w: *mut OrlDnaWriter,
        index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_set_raw_control_name(
        w: *mut OrlDnaWriter,
        index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_set_joint_name(w: *mut OrlDnaWriter, index: u16, name: *const c_char);
    pub fn orl_dna_writer_set_joint_indices(
        w: *mut OrlDnaWriter,
        list_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_lod_joint_mapping(w: *mut OrlDnaWriter, lod: u16, list_index: u16);
    pub fn orl_dna_writer_set_joint_hierarchy(
        w: *mut OrlDnaWriter,
        parents: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_neutral_joint_translations(
        w: *mut OrlDnaWriter,
        translations: *const OrlVec3,
        count: u16,
    );
    pub fn orl_dna_writer_set_neutral_joint_rotations(
        w: *mut OrlDnaWriter,
        rotations: *const OrlVec3,
        count: u16,
    );
    pub fn orl_dna_writer_set_blendshape_channel_name(
        w: *mut OrlDnaWriter,
        index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_set_blendshape_channel_indices(
        w: *mut OrlDnaWriter,
        list_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_lod_blendshape_channel_mapping(
        w: *mut OrlDnaWriter,
        lod: u16,
        list_index: u16,
    );
    pub fn orl_dna_writer_set_animated_map_name(
        w: *mut OrlDnaWriter,
        index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_set_animated_map_indices(
        w: *mut OrlDnaWriter,
        list_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_lod_animated_map_mapping(
        w: *mut OrlDnaWriter,
        lod: u16,
        list_index: u16,
    );
    pub fn orl_dna_writer_set_mesh_name(w: *mut OrlDnaWriter, index: u16, name: *const c_char);
    pub fn orl_dna_writer_set_mesh_indices(
        w: *mut OrlDnaWriter,
        list_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_lod_mesh_mapping(w: *mut OrlDnaWriter, lod: u16, list_index: u16);
    pub fn orl_dna_writer_set_mesh_blendshape_channel_mapping(
        w: *mut OrlDnaWriter,
        lod: u16,
        mesh_index: u16,
        channel_index: u16,
    );

    pub fn orl_dna_writer_set_gui_to_raw_input_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_gui_to_raw_output_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_gui_to_raw_from_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_gui_to_raw_to_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_gui_to_raw_slope_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_gui_to_raw_cut_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_psd_count(w: *mut OrlDnaWriter, count: u16);
    pub fn orl_dna_writer_set_psd_row_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_psd_column_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_psd_values(w: *mut OrlDnaWriter, values: *const f32, count: u16);
    pub fn orl_dna_writer_set_joint_row_count(w: *mut OrlDnaWriter, count: u16);
    pub fn orl_dna_writer_set_joint_column_count(w: *mut OrlDnaWriter, count: u16);
    pub fn orl_dna_writer_set_joint_group_lods(
        w: *mut OrlDnaWriter,
        group_index: u16,
        lods: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_joint_group_input_indices(
        w: *mut OrlDnaWriter,
        group_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_joint_group_output_indices(
        w: *mut OrlDnaWriter,
        group_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_joint_group_values(
        w: *mut OrlDnaWriter,
        group_index: u16,
        values: *const f32,
        count: u32,
    );
    pub fn orl_dna_writer_set_joint_group_joint_indices(
        w: *mut OrlDnaWriter,
        group_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_blendshape_channel_lods(
        w: *mut OrlDnaWriter,
        lods: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_blendshape_channel_input_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_blendshape_channel_output_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_animated_map_lods(
        w: *mut OrlDnaWriter,
        lods: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_animated_map_input_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_animated_map_output_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_animated_map_from_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_animated_map_to_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_animated_map_slope_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_animated_map_cut_values(
        w: *mut OrlDnaWriter,
        values: *const f32,
        count: u16,
    );

    pub fn orl_dna_writer_set_vertex_positions(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        positions: *const OrlVec3,
        count: u32,
    );
    pub fn orl_dna_writer_set_vertex_uvs(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        uvs: *const OrlTexCoord,
        count: u32,
    );
    pub fn orl_dna_writer_set_vertex_normals(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        normals: *const OrlVec3,
        count: u32,
    );
    pub fn orl_dna_writer_set_vertex_layouts(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        layouts: *const OrlVertexLayout,
        count: u32,
    );
    pub fn orl_dna_writer_set_face_vertex_layout_indices(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        face_index: u32,
        layout_indices: *const u32,
        count: u32,
    );
    pub fn orl_dna_writer_set_max_influence_per_vertex(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        max_inf: u16,
    );
    pub fn orl_dna_writer_set_skin_weights_values(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        vertex_index: u32,
        weights: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_skin_weights_joint_indices(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        vertex_index: u32,
        joints: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_blendshape_channel_index(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        target_index: u16,
        channel_index: u16,
    );
    pub fn orl_dna_writer_set_blendshape_target_deltas(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        target_index: u16,
        deltas: *const OrlVec3,
        count: u32,
    );
    pub fn orl_dna_writer_set_blendshape_target_vertex_indices(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        target_index: u16,
        vertex_indices: *const u32,
        count: u32,
    );

    // Writer JointBehaviorMetadata
    pub fn orl_dna_writer_clear_joint_representations(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_joint_translation_representation(
        w: *mut OrlDnaWriter,
        joint_index: u16,
        repr: u8,
    );
    pub fn orl_dna_writer_set_joint_rotation_representation(
        w: *mut OrlDnaWriter,
        joint_index: u16,
        repr: u8,
    );
    pub fn orl_dna_writer_set_joint_scale_representation(
        w: *mut OrlDnaWriter,
        joint_index: u16,
        repr: u8,
    );

    // Writer TwistSwingBehavior
    pub fn orl_dna_writer_clear_twists(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_delete_twist(w: *mut OrlDnaWriter, twist_index: u16);
    pub fn orl_dna_writer_set_twist_setup_axis(w: *mut OrlDnaWriter, twist_index: u16, axis: u8);
    pub fn orl_dna_writer_set_twist_input_control_indices(
        w: *mut OrlDnaWriter,
        twist_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_twist_output_joint_indices(
        w: *mut OrlDnaWriter,
        twist_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_twist_blend_weights(
        w: *mut OrlDnaWriter,
        twist_index: u16,
        weights: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_clear_swings(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_delete_swing(w: *mut OrlDnaWriter, swing_index: u16);
    pub fn orl_dna_writer_set_swing_setup_axis(w: *mut OrlDnaWriter, swing_index: u16, axis: u8);
    pub fn orl_dna_writer_set_swing_input_control_indices(
        w: *mut OrlDnaWriter,
        swing_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_swing_output_joint_indices(
        w: *mut OrlDnaWriter,
        swing_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_swing_blend_weights(
        w: *mut OrlDnaWriter,
        swing_index: u16,
        weights: *const f32,
        count: u16,
    );

    // Writer RBFBehavior
    pub fn orl_dna_writer_clear_rbf_poses(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_rbf_pose_name(
        w: *mut OrlDnaWriter,
        pose_index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_set_rbf_pose_scale(w: *mut OrlDnaWriter, pose_index: u16, scale: f32);
    pub fn orl_dna_writer_clear_rbf_pose_control_names(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_rbf_pose_control_name(
        w: *mut OrlDnaWriter,
        index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_set_rbf_pose_input_control_indices(
        w: *mut OrlDnaWriter,
        pose_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_rbf_pose_output_control_indices(
        w: *mut OrlDnaWriter,
        pose_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_rbf_pose_output_control_weights(
        w: *mut OrlDnaWriter,
        pose_index: u16,
        weights: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_clear_rbf_solvers(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_clear_rbf_solver_indices(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_rbf_solver_indices(
        w: *mut OrlDnaWriter,
        list_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_clear_lod_rbf_solver_mappings(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_lod_rbf_solver_mapping(
        w: *mut OrlDnaWriter,
        lod: u16,
        list_index: u16,
    );
    pub fn orl_dna_writer_set_rbf_solver_name(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_set_rbf_solver_raw_control_indices(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_rbf_solver_pose_indices(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_rbf_solver_raw_control_values(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        values: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_rbf_solver_type(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        solver_type: u8,
    );
    pub fn orl_dna_writer_set_rbf_solver_radius(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        radius: f32,
    );
    pub fn orl_dna_writer_set_rbf_solver_automatic_radius(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        auto_radius: u8,
    );
    pub fn orl_dna_writer_set_rbf_solver_weight_threshold(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        threshold: f32,
    );
    pub fn orl_dna_writer_set_rbf_solver_distance_method(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        method: u8,
    );
    pub fn orl_dna_writer_set_rbf_solver_normalize_method(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        method: u8,
    );
    pub fn orl_dna_writer_set_rbf_solver_function_type(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        fn_type: u8,
    );
    pub fn orl_dna_writer_set_rbf_solver_twist_axis(
        w: *mut OrlDnaWriter,
        solver_index: u16,
        axis: u8,
    );

    // Writer MachineLearnedBehavior
    pub fn orl_dna_writer_clear_ml_control_names(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_ml_control_name(
        w: *mut OrlDnaWriter,
        index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_clear_neural_networks(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_clear_neural_network_indices(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_neural_network_indices(
        w: *mut OrlDnaWriter,
        list_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_clear_lod_neural_network_mappings(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_lod_neural_network_mapping(
        w: *mut OrlDnaWriter,
        lod: u16,
        list_index: u16,
    );
    pub fn orl_dna_writer_clear_mesh_region_names(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_clear_mesh_region_names_for_mesh(w: *mut OrlDnaWriter, mesh_index: u16);
    pub fn orl_dna_writer_set_mesh_region_name(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        region_index: u16,
        name: *const c_char,
    );
    pub fn orl_dna_writer_clear_neural_network_indices_per_mesh_region(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_set_neural_network_indices_for_mesh_region(
        w: *mut OrlDnaWriter,
        mesh_index: u16,
        region_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_delete_neural_network(w: *mut OrlDnaWriter, net_index: u16);
    pub fn orl_dna_writer_set_neural_network_input_indices(
        w: *mut OrlDnaWriter,
        net_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_neural_network_output_indices(
        w: *mut OrlDnaWriter,
        net_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_clear_neural_network_layers(w: *mut OrlDnaWriter, net_index: u16);
    pub fn orl_dna_writer_set_neural_network_layer_activation_function(
        w: *mut OrlDnaWriter,
        net_index: u16,
        layer_index: u16,
        fn_type: u8,
    );
    pub fn orl_dna_writer_set_neural_network_layer_activation_params(
        w: *mut OrlDnaWriter,
        net_index: u16,
        layer_index: u16,
        params: *const f32,
        count: u16,
    );
    pub fn orl_dna_writer_set_neural_network_layer_biases(
        w: *mut OrlDnaWriter,
        net_index: u16,
        layer_index: u16,
        biases: *const f32,
        count: u32,
    );
    pub fn orl_dna_writer_set_neural_network_layer_weights(
        w: *mut OrlDnaWriter,
        net_index: u16,
        layer_index: u16,
        weights: *const f32,
        count: u32,
    );

    // Writer MachineLearnedBehaviorExt
    pub fn orl_dna_writer_clear_ml_ext_data(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_clear_ml_operation_sets(w: *mut OrlDnaWriter, ml_type_index: u16);
    pub fn orl_dna_writer_clear_ml_operations(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
    );
    pub fn orl_dna_writer_set_ml_operation_type(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        op_type: u8,
    );
    pub fn orl_dna_writer_set_ml_operation_parameters(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        params: *const u32,
        count: u16,
    );
    pub fn orl_dna_writer_set_ml_operation_dep_op_set_indices(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_ml_operation_dep_op_indices(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_clear_ml_operation_indices_and_lod_mappings(w: *mut OrlDnaWriter);
    pub fn orl_dna_writer_clear_ml_operation_indices(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
    );
    pub fn orl_dna_writer_clear_lod_ml_operation_mappings(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
    );
    pub fn orl_dna_writer_set_ml_operation_indices(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
        list_index: u16,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_lod_ml_operation_mapping(
        w: *mut OrlDnaWriter,
        ml_type_index: u16,
        ml_op_set_index: u16,
        lod: u16,
        list_index: u16,
    );
    pub fn orl_dna_writer_set_ml_joints_input_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_ml_joints_output_indices(
        w: *mut OrlDnaWriter,
        indices: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_ml_joints_parameter_keys(
        w: *mut OrlDnaWriter,
        keys: *const u16,
        count: u16,
    );
    pub fn orl_dna_writer_set_ml_joints_parameter_values(
        w: *mut OrlDnaWriter,
        values: *const u16,
        count: u16,
    );

    // RigLogic
    pub fn orl_rig_logic_create(
        reader: *const OrlDnaReader,
        config: *const OrlConfig,
    ) -> *mut OrlRigLogic;
    pub fn orl_rig_logic_restore(data: *const u8, len: usize) -> *mut OrlRigLogic;
    pub fn orl_rig_logic_dump(
        rl: *const OrlRigLogic,
        out_buf: *mut *mut u8,
        out_len: *mut usize,
    ) -> i32;
    pub fn orl_rig_logic_destroy(rl: *mut OrlRigLogic);
    pub fn orl_rig_logic_get_configuration(rl: *const OrlRigLogic) -> OrlConfig;
    pub fn orl_rig_logic_get_lod_count(rl: *const OrlRigLogic) -> u16;
    pub fn orl_rig_logic_get_rbf_solver_indices_for_lod(
        rl: *const OrlRigLogic,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_rig_logic_get_ml_operation_indices_for_lod(
        rl: *const OrlRigLogic,
        lod: u16,
        ml_type_index: u16,
        ml_op_set_index: u16,
    ) -> OrlU16Slice;
    pub fn orl_rig_logic_get_blendshape_channel_indices_for_lod(
        rl: *const OrlRigLogic,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_rig_logic_get_animated_map_indices_for_lod(
        rl: *const OrlRigLogic,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_rig_logic_get_joint_indices_for_lod(
        rl: *const OrlRigLogic,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_rig_logic_get_neutral_joint_values(rl: *const OrlRigLogic) -> OrlF32Slice;
    pub fn orl_rig_logic_get_joint_variable_attribute_indices(
        rl: *const OrlRigLogic,
        lod: u16,
    ) -> OrlU16Slice;
    pub fn orl_rig_logic_get_joint_group_count(rl: *const OrlRigLogic) -> u16;
    pub fn orl_rig_logic_get_rbf_solver_count(rl: *const OrlRigLogic) -> u16;
    pub fn orl_rig_logic_get_twist_count(rl: *const OrlRigLogic) -> u16;
    pub fn orl_rig_logic_get_swing_count(rl: *const OrlRigLogic) -> u16;
    pub fn orl_rig_logic_get_mesh_count(rl: *const OrlRigLogic) -> u16;
    pub fn orl_rig_logic_get_mesh_region_count(rl: *const OrlRigLogic, mesh_index: u16) -> u16;
    pub fn orl_rig_logic_get_ml_type_count(rl: *const OrlRigLogic) -> u16;
    pub fn orl_rig_logic_get_ml_operation_set_count(
        rl: *const OrlRigLogic,
        ml_type_index: u16,
    ) -> u16;
    pub fn orl_rig_logic_get_ml_operation_count(
        rl: *const OrlRigLogic,
        ml_type_index: u16,
        ml_op_set_index: u16,
    ) -> u16;

    pub fn orl_rig_logic_map_gui_to_raw(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_map_raw_to_gui(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_calculate_ml_controls(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_calculate_ml_controls_indexed(
        rl: *const OrlRigLogic,
        inst: *mut OrlRigInstance,
        ml_type: u16,
        ml_op_set: u16,
        ml_op: u16,
    );
    pub fn orl_rig_logic_calculate_rbf_controls(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_calculate_rbf_controls_indexed(
        rl: *const OrlRigLogic,
        inst: *mut OrlRigInstance,
        solver_index: u16,
    );
    pub fn orl_rig_logic_calculate_psd_controls(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_calculate_joints(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_calculate_joints_group(
        rl: *const OrlRigLogic,
        inst: *mut OrlRigInstance,
        joint_group_index: u16,
    );
    pub fn orl_rig_logic_calculate_blendshapes(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_calculate_animated_maps(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_calculate(rl: *const OrlRigLogic, inst: *mut OrlRigInstance);
    pub fn orl_rig_logic_collect_calculation_stats(
        rl: *const OrlRigLogic,
        inst: *const OrlRigInstance,
    ) -> OrlStats;

    // RigInstance
    pub fn orl_rig_instance_create(rl: *mut OrlRigLogic) -> *mut OrlRigInstance;
    pub fn orl_rig_instance_destroy(inst: *mut OrlRigInstance);
    pub fn orl_rig_instance_get_lod(inst: *const OrlRigInstance) -> u16;
    pub fn orl_rig_instance_set_lod(inst: *mut OrlRigInstance, lod: u16);

    pub fn orl_rig_instance_get_gui_control_count(inst: *const OrlRigInstance) -> u16;
    pub fn orl_rig_instance_get_gui_control(inst: *const OrlRigInstance, index: u16) -> f32;
    pub fn orl_rig_instance_set_gui_control(inst: *mut OrlRigInstance, index: u16, value: f32);
    pub fn orl_rig_instance_get_gui_control_values(inst: *const OrlRigInstance) -> OrlF32Slice;
    pub fn orl_rig_instance_set_gui_control_values(
        inst: *mut OrlRigInstance,
        values: *const f32,
        len: usize,
    );

    pub fn orl_rig_instance_get_raw_control_count(inst: *const OrlRigInstance) -> u16;
    pub fn orl_rig_instance_get_raw_control(inst: *const OrlRigInstance, index: u16) -> f32;
    pub fn orl_rig_instance_set_raw_control(inst: *mut OrlRigInstance, index: u16, value: f32);
    pub fn orl_rig_instance_get_raw_control_values(inst: *const OrlRigInstance) -> OrlF32Slice;
    pub fn orl_rig_instance_set_raw_control_values(
        inst: *mut OrlRigInstance,
        values: *const f32,
        len: usize,
    );

    pub fn orl_rig_instance_get_psd_control_count(inst: *const OrlRigInstance) -> u16;
    pub fn orl_rig_instance_get_psd_control(inst: *const OrlRigInstance, index: u16) -> f32;
    pub fn orl_rig_instance_get_psd_control_values(inst: *const OrlRigInstance) -> OrlF32Slice;

    pub fn orl_rig_instance_get_ml_control_count(inst: *const OrlRigInstance) -> u16;
    pub fn orl_rig_instance_get_ml_control(inst: *const OrlRigInstance, index: u16) -> f32;
    pub fn orl_rig_instance_get_ml_control_values(inst: *const OrlRigInstance) -> OrlF32Slice;
    pub fn orl_rig_instance_get_ml_type_count(inst: *const OrlRigInstance) -> u16;
    pub fn orl_rig_instance_get_ml_operation_set_count(
        inst: *const OrlRigInstance,
        ml_type_index: u16,
    ) -> u16;
    pub fn orl_rig_instance_get_ml_operation_count(
        inst: *const OrlRigInstance,
        ml_type_index: u16,
        ml_op_set_index: u16,
    ) -> u16;
    pub fn orl_rig_instance_get_ml_mask_values(inst: *const OrlRigInstance) -> OrlF32Slice;
    pub fn orl_rig_instance_set_ml_mask_values(
        inst: *mut OrlRigInstance,
        values: *const f32,
        len: usize,
    );

    pub fn orl_rig_instance_get_rbf_control_count(inst: *const OrlRigInstance) -> u16;
    pub fn orl_rig_instance_get_rbf_control(inst: *const OrlRigInstance, index: u16) -> f32;
    pub fn orl_rig_instance_get_rbf_control_values(inst: *const OrlRigInstance) -> OrlF32Slice;

    pub fn orl_rig_instance_get_joint_outputs(inst: *const OrlRigInstance) -> OrlF32Slice;
    pub fn orl_rig_instance_get_blendshape_outputs(inst: *const OrlRigInstance) -> OrlF32Slice;
    pub fn orl_rig_instance_get_animated_map_outputs(inst: *const OrlRigInstance) -> OrlF32Slice;
}
