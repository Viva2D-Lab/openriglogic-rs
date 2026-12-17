#pragma once

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct OrlDnaReader OrlDnaReader;
typedef struct OrlDnaWriter OrlDnaWriter;
typedef struct OrlRigLogic OrlRigLogic;
typedef struct OrlRigInstance OrlRigInstance;

typedef struct OrlStringView {
    const char* ptr;
    size_t len;
} OrlStringView;

typedef struct OrlF32Slice {
    const float* ptr;
    size_t len;
} OrlF32Slice;

typedef struct OrlU16Slice {
    const uint16_t* ptr;
    size_t len;
} OrlU16Slice;

typedef struct OrlU32Slice {
    const uint32_t* ptr;
    size_t len;
} OrlU32Slice;

typedef struct OrlVec3 {
    float x;
    float y;
    float z;
} OrlVec3;

typedef struct OrlTexCoord {
    float u;
    float v;
} OrlTexCoord;

typedef struct OrlVertexLayout {
    uint32_t position;
    uint32_t texture_coordinate;
    uint32_t normal;
} OrlVertexLayout;

typedef struct OrlMeshBlendShapeChannelMapping {
    uint16_t mesh_index;
    uint16_t blendshape_channel_index;
} OrlMeshBlendShapeChannelMapping;

typedef struct OrlCoordinateSystem {
    uint8_t x_axis;
    uint8_t y_axis;
    uint8_t z_axis;
} OrlCoordinateSystem;

typedef struct OrlRotationSign {
    uint8_t x;
    uint8_t y;
    uint8_t z;
} OrlRotationSign;

typedef struct OrlDnaLoadConfig {
    uint8_t data_layer;                        /* 0=All, 1=Descriptor, 2=Definition, 3=Behavior, 4=Geometry, 5=GeometryWithoutBlendShapes, 6=ML, 7=RBF, 8=JointBehaviorMetadata, 9=TwistSwing */
    uint8_t unknown_layer_policy;              /* 0=Preserve, 1=Ignore */
    uint16_t max_lod;                          /* 0 = highest detail */
    uint16_t min_lod;                          /* 0xFFFF = all */
    const uint16_t* lods_ptr;                  /* optional explicit LOD list */
    size_t lods_len;
    uint8_t coordinate_system_transform_policy; /* 0=Preserve, 1=Transform */
    OrlCoordinateSystem coordinate_system;
    uint8_t rotation_sequence;
    OrlRotationSign rotation_sign;
    uint8_t face_winding_order;                /* 0=CCW, 1=CW */
} OrlDnaLoadConfig;

typedef struct OrlConfig {
    uint8_t calculation_type;       /* 0=Scalar, 1=SSE, 2=AVX, 3=NEON, 4=AnyVector, 5=AVX512F */
    uint8_t floating_point_type;    /* 0=Float, 1=HalfFloat */
    uint8_t floating_point_model;   /* 0=Precise, 1=Fast */
    uint8_t rotation_type;          /* 3=EulerAngles, 4=Quaternions */
    uint8_t load_joints;
    uint8_t load_blendshapes;
    uint8_t load_animated_maps;
    uint8_t load_ml_behavior;
    uint8_t load_rbf_behavior;
    uint8_t load_twist_swing_behavior;
    float translation_pruning_threshold;
    float rotation_pruning_threshold;
    float scale_pruning_threshold;
} OrlConfig;

typedef struct OrlStats {
    uint8_t calculation_type;
    uint8_t floating_point_type;
    uint8_t floating_point_model;
    uint16_t rbf_solver_count;
    uint16_t ml_operation_count;
    uint16_t psd_count;
    uint16_t blendshape_channel_count;
    uint16_t animated_map_count;
    uint16_t joint_count;
    uint32_t joint_delta_value_count;
} OrlStats;

/* Thread-local error & library info */
OrlStringView orl_last_error(void);
OrlStringView orl_version_string(void);
void orl_free_bytes(uint8_t* buf);

/* DNA Reader */
OrlDnaReader* orl_dna_reader_from_file(const char* path, const OrlDnaLoadConfig* config);
OrlDnaReader* orl_dna_reader_from_bytes(const uint8_t* data, size_t len, const OrlDnaLoadConfig* config);
OrlDnaReader* orl_dna_reader_from_json_file(const char* path);
OrlDnaReader* orl_dna_reader_from_json_bytes(const uint8_t* data, size_t len);
void orl_dna_reader_destroy(OrlDnaReader* reader);

/* Header & Descriptor */
uint16_t orl_dna_get_file_format_generation(const OrlDnaReader* reader);
uint16_t orl_dna_get_file_format_version(const OrlDnaReader* reader);
OrlStringView orl_dna_get_name(const OrlDnaReader* reader);
uint8_t orl_dna_get_archetype(const OrlDnaReader* reader);
uint8_t orl_dna_get_gender(const OrlDnaReader* reader);
uint16_t orl_dna_get_age(const OrlDnaReader* reader);
uint32_t orl_dna_get_metadata_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_metadata_key(const OrlDnaReader* reader, uint32_t index);
OrlStringView orl_dna_get_metadata_value(const OrlDnaReader* reader, const char* key);
uint16_t orl_dna_get_lod_count(const OrlDnaReader* reader);
uint16_t orl_dna_get_db_max_lod(const OrlDnaReader* reader);
OrlStringView orl_dna_get_db_complexity(const OrlDnaReader* reader);
OrlStringView orl_dna_get_db_name(const OrlDnaReader* reader);
uint8_t orl_dna_get_translation_unit(const OrlDnaReader* reader);
uint8_t orl_dna_get_rotation_unit(const OrlDnaReader* reader);
OrlCoordinateSystem orl_dna_get_coordinate_system(const OrlDnaReader* reader);
uint8_t orl_dna_get_rotation_sequence(const OrlDnaReader* reader);
OrlRotationSign orl_dna_get_rotation_sign(const OrlDnaReader* reader);
uint8_t orl_dna_get_face_winding_order(const OrlDnaReader* reader);

/* Definition */
uint16_t orl_dna_get_gui_control_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_gui_control_name(const OrlDnaReader* reader, uint16_t index);
uint16_t orl_dna_get_raw_control_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_raw_control_name(const OrlDnaReader* reader, uint16_t index);
uint16_t orl_dna_get_joint_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_joint_name(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_joint_indices_for_lod(const OrlDnaReader* reader, uint16_t lod);
uint16_t orl_dna_get_joint_parent_index(const OrlDnaReader* reader, uint16_t index);
OrlVec3 orl_dna_get_neutral_joint_translation(const OrlDnaReader* reader, uint16_t index);
OrlVec3 orl_dna_get_neutral_joint_rotation(const OrlDnaReader* reader, uint16_t index);
uint16_t orl_dna_get_blendshape_channel_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_blendshape_channel_name(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_blendshape_channel_indices_for_lod(const OrlDnaReader* reader, uint16_t lod);
uint16_t orl_dna_get_animated_map_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_animated_map_name(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_animated_map_indices_for_lod(const OrlDnaReader* reader, uint16_t lod);
uint16_t orl_dna_get_mesh_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_mesh_name(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_mesh_indices_for_lod(const OrlDnaReader* reader, uint16_t lod);
uint16_t orl_dna_get_mesh_blendshape_channel_mapping_count(const OrlDnaReader* reader);
OrlMeshBlendShapeChannelMapping orl_dna_get_mesh_blendshape_channel_mapping(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_mesh_blendshape_channel_mapping_indices_for_lod(const OrlDnaReader* reader, uint16_t lod);

/* Behavior */
OrlU16Slice orl_dna_get_gui_to_raw_input_indices(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_gui_to_raw_output_indices(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_gui_to_raw_from_values(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_gui_to_raw_to_values(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_gui_to_raw_slope_values(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_gui_to_raw_cut_values(const OrlDnaReader* reader);
uint16_t orl_dna_get_psd_count(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_psd_row_indices(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_psd_column_indices(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_psd_values(const OrlDnaReader* reader);
uint16_t orl_dna_get_joint_row_count(const OrlDnaReader* reader);
uint16_t orl_dna_get_joint_column_count(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_joint_variable_attribute_indices(const OrlDnaReader* reader, uint16_t lod);
uint16_t orl_dna_get_joint_group_count(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_joint_group_lods(const OrlDnaReader* reader, uint16_t group_index);
OrlU16Slice orl_dna_get_joint_group_input_indices(const OrlDnaReader* reader, uint16_t group_index);
OrlU16Slice orl_dna_get_joint_group_output_indices(const OrlDnaReader* reader, uint16_t group_index);
OrlF32Slice orl_dna_get_joint_group_values(const OrlDnaReader* reader, uint16_t group_index);
OrlU16Slice orl_dna_get_joint_group_joint_indices(const OrlDnaReader* reader, uint16_t group_index);
OrlU16Slice orl_dna_get_blendshape_channel_lods(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_blendshape_channel_input_indices(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_blendshape_channel_output_indices(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_animated_map_lods(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_animated_map_input_indices(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_animated_map_output_indices(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_animated_map_from_values(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_animated_map_to_values(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_animated_map_slope_values(const OrlDnaReader* reader);
OrlF32Slice orl_dna_get_animated_map_cut_values(const OrlDnaReader* reader);

/* Geometry */
uint32_t orl_dna_get_vertex_position_count(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_position_xs(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_position_ys(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_position_zs(const OrlDnaReader* reader, uint16_t mesh_index);
uint32_t orl_dna_get_vertex_uv_count(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_uv_us(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_uv_vs(const OrlDnaReader* reader, uint16_t mesh_index);
uint32_t orl_dna_get_vertex_normal_count(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_normal_xs(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_normal_ys(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_vertex_normal_zs(const OrlDnaReader* reader, uint16_t mesh_index);
uint32_t orl_dna_get_vertex_layout_count(const OrlDnaReader* reader, uint16_t mesh_index);
OrlU32Slice orl_dna_get_vertex_layout_position_indices(const OrlDnaReader* reader, uint16_t mesh_index);
OrlU32Slice orl_dna_get_vertex_layout_uv_indices(const OrlDnaReader* reader, uint16_t mesh_index);
OrlU32Slice orl_dna_get_vertex_layout_normal_indices(const OrlDnaReader* reader, uint16_t mesh_index);
uint32_t orl_dna_get_face_count(const OrlDnaReader* reader, uint16_t mesh_index);
OrlU32Slice orl_dna_get_face_vertex_layout_indices(const OrlDnaReader* reader, uint16_t mesh_index, uint32_t face_index);
uint16_t orl_dna_get_max_influence_per_vertex(const OrlDnaReader* reader, uint16_t mesh_index);
uint32_t orl_dna_get_skin_weights_count(const OrlDnaReader* reader, uint16_t mesh_index);
OrlF32Slice orl_dna_get_skin_weights_values(const OrlDnaReader* reader, uint16_t mesh_index, uint32_t vertex_index);
OrlU16Slice orl_dna_get_skin_weights_joint_indices(const OrlDnaReader* reader, uint16_t mesh_index, uint32_t vertex_index);
uint16_t orl_dna_get_blendshape_target_count(const OrlDnaReader* reader, uint16_t mesh_index);
uint16_t orl_dna_get_blendshape_channel_index(const OrlDnaReader* reader, uint16_t mesh_index, uint16_t target_index);
OrlU32Slice orl_dna_get_blendshape_target_vertex_indices(const OrlDnaReader* reader, uint16_t mesh_index, uint16_t target_index);
OrlF32Slice orl_dna_get_blendshape_target_delta_xs(const OrlDnaReader* reader, uint16_t mesh_index, uint16_t target_index);
OrlF32Slice orl_dna_get_blendshape_target_delta_ys(const OrlDnaReader* reader, uint16_t mesh_index, uint16_t target_index);
OrlF32Slice orl_dna_get_blendshape_target_delta_zs(const OrlDnaReader* reader, uint16_t mesh_index, uint16_t target_index);

/* JointBehaviorMetadata */
uint8_t orl_dna_get_joint_translation_representation(const OrlDnaReader* reader, uint16_t joint_index);
uint8_t orl_dna_get_joint_rotation_representation(const OrlDnaReader* reader, uint16_t joint_index);
uint8_t orl_dna_get_joint_scale_representation(const OrlDnaReader* reader, uint16_t joint_index);

/* TwistSwingBehavior */
uint16_t orl_dna_get_twist_count(const OrlDnaReader* reader);
uint8_t orl_dna_get_twist_setup_axis(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_twist_input_control_indices(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_twist_output_joint_indices(const OrlDnaReader* reader, uint16_t index);
OrlF32Slice orl_dna_get_twist_blend_weights(const OrlDnaReader* reader, uint16_t index);
uint16_t orl_dna_get_swing_count(const OrlDnaReader* reader);
uint8_t orl_dna_get_swing_setup_axis(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_swing_input_control_indices(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_swing_output_joint_indices(const OrlDnaReader* reader, uint16_t index);
OrlF32Slice orl_dna_get_swing_blend_weights(const OrlDnaReader* reader, uint16_t index);

/* RBFBehavior */
uint16_t orl_dna_get_rbf_pose_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_rbf_pose_name(const OrlDnaReader* reader, uint16_t pose_index);
float orl_dna_get_rbf_pose_scale(const OrlDnaReader* reader, uint16_t pose_index);
OrlU16Slice orl_dna_get_rbf_pose_joint_output_indices(const OrlDnaReader* reader, uint16_t pose_index);
OrlU16Slice orl_dna_get_rbf_pose_blendshape_channel_output_indices(const OrlDnaReader* reader, uint16_t pose_index);
OrlU16Slice orl_dna_get_rbf_pose_animated_map_output_indices(const OrlDnaReader* reader, uint16_t pose_index);
OrlF32Slice orl_dna_get_rbf_pose_joint_output_values(const OrlDnaReader* reader, uint16_t pose_index);
uint16_t orl_dna_get_rbf_pose_control_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_rbf_pose_control_name(const OrlDnaReader* reader, uint16_t index);
OrlU16Slice orl_dna_get_rbf_pose_input_control_indices(const OrlDnaReader* reader, uint16_t pose_index);
OrlU16Slice orl_dna_get_rbf_pose_output_control_indices(const OrlDnaReader* reader, uint16_t pose_index);
OrlF32Slice orl_dna_get_rbf_pose_output_control_weights(const OrlDnaReader* reader, uint16_t pose_index);
uint16_t orl_dna_get_rbf_solver_count(const OrlDnaReader* reader);
uint16_t orl_dna_get_rbf_solver_index_list_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_rbf_solver_name(const OrlDnaReader* reader, uint16_t solver_index);
OrlU16Slice orl_dna_get_rbf_solver_indices_for_lod(const OrlDnaReader* reader, uint16_t lod);
OrlU16Slice orl_dna_get_rbf_solver_raw_control_indices(const OrlDnaReader* reader, uint16_t solver_index);
OrlU16Slice orl_dna_get_rbf_solver_pose_indices(const OrlDnaReader* reader, uint16_t solver_index);
OrlF32Slice orl_dna_get_rbf_solver_raw_control_values(const OrlDnaReader* reader, uint16_t solver_index);
uint8_t orl_dna_get_rbf_solver_type(const OrlDnaReader* reader, uint16_t solver_index);
float orl_dna_get_rbf_solver_radius(const OrlDnaReader* reader, uint16_t solver_index);
uint8_t orl_dna_get_rbf_solver_automatic_radius(const OrlDnaReader* reader, uint16_t solver_index);
float orl_dna_get_rbf_solver_weight_threshold(const OrlDnaReader* reader, uint16_t solver_index);
uint8_t orl_dna_get_rbf_solver_distance_method(const OrlDnaReader* reader, uint16_t solver_index);
uint8_t orl_dna_get_rbf_solver_normalize_method(const OrlDnaReader* reader, uint16_t solver_index);
uint8_t orl_dna_get_rbf_solver_function_type(const OrlDnaReader* reader, uint16_t solver_index);
uint8_t orl_dna_get_rbf_solver_twist_axis(const OrlDnaReader* reader, uint16_t solver_index);

/* MachineLearnedBehavior */
uint16_t orl_dna_get_ml_control_count(const OrlDnaReader* reader);
OrlStringView orl_dna_get_ml_control_name(const OrlDnaReader* reader, uint16_t index);
uint16_t orl_dna_get_neural_network_count(const OrlDnaReader* reader);
uint16_t orl_dna_get_neural_network_index_list_count(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_neural_network_indices_for_lod(const OrlDnaReader* reader, uint16_t lod);
uint16_t orl_dna_get_mesh_region_count(const OrlDnaReader* reader, uint16_t mesh_index);
OrlStringView orl_dna_get_mesh_region_name(const OrlDnaReader* reader, uint16_t mesh_index, uint16_t region_index);
OrlU16Slice orl_dna_get_neural_network_indices_for_mesh_region(const OrlDnaReader* reader, uint16_t mesh_index, uint16_t region_index);
OrlU16Slice orl_dna_get_neural_network_input_indices(const OrlDnaReader* reader, uint16_t net_index);
OrlU16Slice orl_dna_get_neural_network_output_indices(const OrlDnaReader* reader, uint16_t net_index);
uint16_t orl_dna_get_neural_network_layer_count(const OrlDnaReader* reader, uint16_t net_index);
uint8_t orl_dna_get_neural_network_layer_activation_function(const OrlDnaReader* reader, uint16_t net_index, uint16_t layer_index);
OrlF32Slice orl_dna_get_neural_network_layer_activation_params(const OrlDnaReader* reader, uint16_t net_index, uint16_t layer_index);
OrlF32Slice orl_dna_get_neural_network_layer_biases(const OrlDnaReader* reader, uint16_t net_index, uint16_t layer_index);
OrlF32Slice orl_dna_get_neural_network_layer_weights(const OrlDnaReader* reader, uint16_t net_index, uint16_t layer_index);

/* MachineLearnedBehaviorExt */
uint16_t orl_dna_get_ml_type_count(const OrlDnaReader* reader);
uint16_t orl_dna_get_ml_operation_set_count(const OrlDnaReader* reader, uint16_t ml_type_index);
uint16_t orl_dna_get_ml_operation_count(const OrlDnaReader* reader, uint16_t ml_type_index, uint16_t ml_op_set_index);
uint8_t orl_dna_get_ml_operation_type(const OrlDnaReader* reader, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index);
OrlU32Slice orl_dna_get_ml_operation_parameters(const OrlDnaReader* reader, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index);
OrlU16Slice orl_dna_get_ml_operation_dep_op_set_indices(const OrlDnaReader* reader, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index);
OrlU16Slice orl_dna_get_ml_operation_dep_op_indices(const OrlDnaReader* reader, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index);
uint16_t orl_dna_get_ml_operation_index_list_count(const OrlDnaReader* reader, uint16_t ml_type_index, uint16_t ml_op_set_index);
OrlU16Slice orl_dna_get_ml_operation_indices_for_lod(const OrlDnaReader* reader, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t lod);
OrlU16Slice orl_dna_get_ml_joints_input_indices(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_ml_joints_output_indices(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_ml_joints_parameter_keys(const OrlDnaReader* reader);
OrlU16Slice orl_dna_get_ml_joints_parameter_values(const OrlDnaReader* reader);

/* DNA Writer */
OrlDnaWriter* orl_dna_writer_create_binary_file(const char* path);
OrlDnaWriter* orl_dna_writer_create_binary_memory(void);
OrlDnaWriter* orl_dna_writer_create_json_file(const char* path, uint32_t indent_width);
OrlDnaWriter* orl_dna_writer_create_json_memory(uint32_t indent_width);
void orl_dna_writer_destroy(OrlDnaWriter* writer);
int orl_dna_writer_write(OrlDnaWriter* writer);
int orl_dna_writer_finish_memory(OrlDnaWriter* writer, uint8_t** out_buf, size_t* out_len);
void orl_dna_writer_set_from(OrlDnaWriter* writer, const OrlDnaReader* reader, uint8_t data_layer, uint8_t unknown_layer_policy);

/* Writer Header & Descriptor */
void orl_dna_writer_set_file_format_generation(OrlDnaWriter* w, uint16_t generation);
void orl_dna_writer_set_file_format_version(OrlDnaWriter* w, uint16_t version);
void orl_dna_writer_set_name(OrlDnaWriter* w, const char* name);
void orl_dna_writer_set_archetype(OrlDnaWriter* w, uint8_t archetype);
void orl_dna_writer_set_gender(OrlDnaWriter* w, uint8_t gender);
void orl_dna_writer_set_age(OrlDnaWriter* w, uint16_t age);
void orl_dna_writer_clear_metadata(OrlDnaWriter* w);
void orl_dna_writer_set_metadata(OrlDnaWriter* w, const char* key, const char* value);
void orl_dna_writer_set_translation_unit(OrlDnaWriter* w, uint8_t unit);
void orl_dna_writer_set_rotation_unit(OrlDnaWriter* w, uint8_t unit);
void orl_dna_writer_set_coordinate_system(OrlDnaWriter* w, OrlCoordinateSystem cs);
void orl_dna_writer_set_lod_count(OrlDnaWriter* w, uint16_t lod_count);
void orl_dna_writer_set_db_max_lod(OrlDnaWriter* w, uint16_t lod);
void orl_dna_writer_set_db_complexity(OrlDnaWriter* w, const char* complexity);
void orl_dna_writer_set_db_name(OrlDnaWriter* w, const char* name);

/* Writer Definition */
void orl_dna_writer_set_gui_control_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_set_raw_control_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_set_joint_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_set_joint_indices(OrlDnaWriter* w, uint16_t list_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_lod_joint_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t list_index);
void orl_dna_writer_set_joint_hierarchy(OrlDnaWriter* w, const uint16_t* parents, uint16_t count);
void orl_dna_writer_set_neutral_joint_translations(OrlDnaWriter* w, const OrlVec3* translations, uint16_t count);
void orl_dna_writer_set_neutral_joint_rotations(OrlDnaWriter* w, const OrlVec3* rotations, uint16_t count);
void orl_dna_writer_set_blendshape_channel_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_set_blendshape_channel_indices(OrlDnaWriter* w, uint16_t list_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_lod_blendshape_channel_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t list_index);
void orl_dna_writer_set_animated_map_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_set_animated_map_indices(OrlDnaWriter* w, uint16_t list_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_lod_animated_map_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t list_index);
void orl_dna_writer_set_mesh_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_set_mesh_indices(OrlDnaWriter* w, uint16_t list_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_lod_mesh_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t list_index);
void orl_dna_writer_set_mesh_blendshape_channel_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t mesh_index, uint16_t channel_index);

/* Writer Behavior */
void orl_dna_writer_set_gui_to_raw_input_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_gui_to_raw_output_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_gui_to_raw_from_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_gui_to_raw_to_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_gui_to_raw_slope_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_gui_to_raw_cut_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_psd_count(OrlDnaWriter* w, uint16_t count);
void orl_dna_writer_set_psd_row_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_psd_column_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_psd_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_joint_row_count(OrlDnaWriter* w, uint16_t count);
void orl_dna_writer_set_joint_column_count(OrlDnaWriter* w, uint16_t count);
void orl_dna_writer_set_joint_group_lods(OrlDnaWriter* w, uint16_t group_index, const uint16_t* lods, uint16_t count);
void orl_dna_writer_set_joint_group_input_indices(OrlDnaWriter* w, uint16_t group_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_joint_group_output_indices(OrlDnaWriter* w, uint16_t group_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_joint_group_values(OrlDnaWriter* w, uint16_t group_index, const float* values, uint32_t count);
void orl_dna_writer_set_joint_group_joint_indices(OrlDnaWriter* w, uint16_t group_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_blendshape_channel_lods(OrlDnaWriter* w, const uint16_t* lods, uint16_t count);
void orl_dna_writer_set_blendshape_channel_input_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_blendshape_channel_output_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_animated_map_lods(OrlDnaWriter* w, const uint16_t* lods, uint16_t count);
void orl_dna_writer_set_animated_map_input_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_animated_map_output_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_animated_map_from_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_animated_map_to_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_animated_map_slope_values(OrlDnaWriter* w, const float* values, uint16_t count);
void orl_dna_writer_set_animated_map_cut_values(OrlDnaWriter* w, const float* values, uint16_t count);

/* Writer Geometry */
void orl_dna_writer_set_vertex_positions(OrlDnaWriter* w, uint16_t mesh_index, const OrlVec3* positions, uint32_t count);
void orl_dna_writer_set_vertex_uvs(OrlDnaWriter* w, uint16_t mesh_index, const OrlTexCoord* uvs, uint32_t count);
void orl_dna_writer_set_vertex_normals(OrlDnaWriter* w, uint16_t mesh_index, const OrlVec3* normals, uint32_t count);
void orl_dna_writer_set_vertex_layouts(OrlDnaWriter* w, uint16_t mesh_index, const OrlVertexLayout* layouts, uint32_t count);
void orl_dna_writer_set_face_vertex_layout_indices(OrlDnaWriter* w, uint16_t mesh_index, uint32_t face_index, const uint32_t* layout_indices, uint32_t count);
void orl_dna_writer_set_max_influence_per_vertex(OrlDnaWriter* w, uint16_t mesh_index, uint16_t max_inf);
void orl_dna_writer_set_skin_weights_values(OrlDnaWriter* w, uint16_t mesh_index, uint32_t vertex_index, const float* weights, uint16_t count);
void orl_dna_writer_set_skin_weights_joint_indices(OrlDnaWriter* w, uint16_t mesh_index, uint32_t vertex_index, const uint16_t* joints, uint16_t count);
void orl_dna_writer_set_blendshape_channel_index(OrlDnaWriter* w, uint16_t mesh_index, uint16_t target_index, uint16_t channel_index);
void orl_dna_writer_set_blendshape_target_deltas(OrlDnaWriter* w, uint16_t mesh_index, uint16_t target_index, const OrlVec3* deltas, uint32_t count);
void orl_dna_writer_set_blendshape_target_vertex_indices(OrlDnaWriter* w, uint16_t mesh_index, uint16_t target_index, const uint32_t* vertex_indices, uint32_t count);

/* Writer JointBehaviorMetadata */
void orl_dna_writer_clear_joint_representations(OrlDnaWriter* w);
void orl_dna_writer_set_joint_translation_representation(OrlDnaWriter* w, uint16_t joint_index, uint8_t repr);
void orl_dna_writer_set_joint_rotation_representation(OrlDnaWriter* w, uint16_t joint_index, uint8_t repr);
void orl_dna_writer_set_joint_scale_representation(OrlDnaWriter* w, uint16_t joint_index, uint8_t repr);

/* Writer TwistSwingBehavior */
void orl_dna_writer_clear_twists(OrlDnaWriter* w);
void orl_dna_writer_delete_twist(OrlDnaWriter* w, uint16_t twist_index);
void orl_dna_writer_set_twist_setup_axis(OrlDnaWriter* w, uint16_t twist_index, uint8_t axis);
void orl_dna_writer_set_twist_input_control_indices(OrlDnaWriter* w, uint16_t twist_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_twist_output_joint_indices(OrlDnaWriter* w, uint16_t twist_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_twist_blend_weights(OrlDnaWriter* w, uint16_t twist_index, const float* weights, uint16_t count);
void orl_dna_writer_clear_swings(OrlDnaWriter* w);
void orl_dna_writer_delete_swing(OrlDnaWriter* w, uint16_t swing_index);
void orl_dna_writer_set_swing_setup_axis(OrlDnaWriter* w, uint16_t swing_index, uint8_t axis);
void orl_dna_writer_set_swing_input_control_indices(OrlDnaWriter* w, uint16_t swing_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_swing_output_joint_indices(OrlDnaWriter* w, uint16_t swing_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_swing_blend_weights(OrlDnaWriter* w, uint16_t swing_index, const float* weights, uint16_t count);

/* Writer RBFBehavior */
void orl_dna_writer_clear_rbf_poses(OrlDnaWriter* w);
void orl_dna_writer_set_rbf_pose_name(OrlDnaWriter* w, uint16_t pose_index, const char* name);
void orl_dna_writer_set_rbf_pose_scale(OrlDnaWriter* w, uint16_t pose_index, float scale);
void orl_dna_writer_clear_rbf_pose_control_names(OrlDnaWriter* w);
void orl_dna_writer_set_rbf_pose_control_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_set_rbf_pose_input_control_indices(OrlDnaWriter* w, uint16_t pose_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_rbf_pose_output_control_indices(OrlDnaWriter* w, uint16_t pose_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_rbf_pose_output_control_weights(OrlDnaWriter* w, uint16_t pose_index, const float* weights, uint16_t count);
void orl_dna_writer_clear_rbf_solvers(OrlDnaWriter* w);
void orl_dna_writer_clear_rbf_solver_indices(OrlDnaWriter* w);
void orl_dna_writer_set_rbf_solver_indices(OrlDnaWriter* w, uint16_t list_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_clear_lod_rbf_solver_mappings(OrlDnaWriter* w);
void orl_dna_writer_set_lod_rbf_solver_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t list_index);
void orl_dna_writer_set_rbf_solver_name(OrlDnaWriter* w, uint16_t solver_index, const char* name);
void orl_dna_writer_set_rbf_solver_raw_control_indices(OrlDnaWriter* w, uint16_t solver_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_rbf_solver_pose_indices(OrlDnaWriter* w, uint16_t solver_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_rbf_solver_raw_control_values(OrlDnaWriter* w, uint16_t solver_index, const float* values, uint16_t count);
void orl_dna_writer_set_rbf_solver_type(OrlDnaWriter* w, uint16_t solver_index, uint8_t solver_type);
void orl_dna_writer_set_rbf_solver_radius(OrlDnaWriter* w, uint16_t solver_index, float radius);
void orl_dna_writer_set_rbf_solver_automatic_radius(OrlDnaWriter* w, uint16_t solver_index, uint8_t auto_radius);
void orl_dna_writer_set_rbf_solver_weight_threshold(OrlDnaWriter* w, uint16_t solver_index, float threshold);
void orl_dna_writer_set_rbf_solver_distance_method(OrlDnaWriter* w, uint16_t solver_index, uint8_t method);
void orl_dna_writer_set_rbf_solver_normalize_method(OrlDnaWriter* w, uint16_t solver_index, uint8_t method);
void orl_dna_writer_set_rbf_solver_function_type(OrlDnaWriter* w, uint16_t solver_index, uint8_t fn_type);
void orl_dna_writer_set_rbf_solver_twist_axis(OrlDnaWriter* w, uint16_t solver_index, uint8_t axis);

/* Writer MachineLearnedBehavior */
void orl_dna_writer_clear_ml_control_names(OrlDnaWriter* w);
void orl_dna_writer_set_ml_control_name(OrlDnaWriter* w, uint16_t index, const char* name);
void orl_dna_writer_clear_neural_networks(OrlDnaWriter* w);
void orl_dna_writer_clear_neural_network_indices(OrlDnaWriter* w);
void orl_dna_writer_set_neural_network_indices(OrlDnaWriter* w, uint16_t list_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_clear_lod_neural_network_mappings(OrlDnaWriter* w);
void orl_dna_writer_set_lod_neural_network_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t list_index);
void orl_dna_writer_clear_mesh_region_names(OrlDnaWriter* w);
void orl_dna_writer_clear_mesh_region_names_for_mesh(OrlDnaWriter* w, uint16_t mesh_index);
void orl_dna_writer_set_mesh_region_name(OrlDnaWriter* w, uint16_t mesh_index, uint16_t region_index, const char* name);
void orl_dna_writer_clear_neural_network_indices_per_mesh_region(OrlDnaWriter* w);
void orl_dna_writer_set_neural_network_indices_for_mesh_region(OrlDnaWriter* w, uint16_t mesh_index, uint16_t region_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_delete_neural_network(OrlDnaWriter* w, uint16_t net_index);
void orl_dna_writer_set_neural_network_input_indices(OrlDnaWriter* w, uint16_t net_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_neural_network_output_indices(OrlDnaWriter* w, uint16_t net_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_clear_neural_network_layers(OrlDnaWriter* w, uint16_t net_index);
void orl_dna_writer_set_neural_network_layer_activation_function(OrlDnaWriter* w, uint16_t net_index, uint16_t layer_index, uint8_t fn_type);
void orl_dna_writer_set_neural_network_layer_activation_params(OrlDnaWriter* w, uint16_t net_index, uint16_t layer_index, const float* params, uint16_t count);
void orl_dna_writer_set_neural_network_layer_biases(OrlDnaWriter* w, uint16_t net_index, uint16_t layer_index, const float* biases, uint32_t count);
void orl_dna_writer_set_neural_network_layer_weights(OrlDnaWriter* w, uint16_t net_index, uint16_t layer_index, const float* weights, uint32_t count);

/* Writer MachineLearnedBehaviorExt */
void orl_dna_writer_clear_ml_ext_data(OrlDnaWriter* w);
void orl_dna_writer_clear_ml_operation_sets(OrlDnaWriter* w, uint16_t ml_type_index);
void orl_dna_writer_clear_ml_operations(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index);
void orl_dna_writer_set_ml_operation_type(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index, uint8_t op_type);
void orl_dna_writer_set_ml_operation_parameters(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index, const uint32_t* params, uint16_t count);
void orl_dna_writer_set_ml_operation_dep_op_set_indices(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_ml_operation_dep_op_indices(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t ml_op_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_clear_ml_operation_indices_and_lod_mappings(OrlDnaWriter* w);
void orl_dna_writer_clear_ml_operation_indices(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index);
void orl_dna_writer_clear_lod_ml_operation_mappings(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index);
void orl_dna_writer_set_ml_operation_indices(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t list_index, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_lod_ml_operation_mapping(OrlDnaWriter* w, uint16_t ml_type_index, uint16_t ml_op_set_index, uint16_t lod, uint16_t list_index);
void orl_dna_writer_set_ml_joints_input_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_ml_joints_output_indices(OrlDnaWriter* w, const uint16_t* indices, uint16_t count);
void orl_dna_writer_set_ml_joints_parameter_keys(OrlDnaWriter* w, const uint16_t* keys, uint16_t count);
void orl_dna_writer_set_ml_joints_parameter_values(OrlDnaWriter* w, const uint16_t* values, uint16_t count);

/* RigLogic */
OrlRigLogic* orl_rig_logic_create(const OrlDnaReader* reader, const OrlConfig* config);
OrlRigLogic* orl_rig_logic_restore(const uint8_t* data, size_t len);
int orl_rig_logic_dump(const OrlRigLogic* rl, uint8_t** out_buf, size_t* out_len);
void orl_rig_logic_destroy(OrlRigLogic* rl);

OrlConfig orl_rig_logic_get_configuration(const OrlRigLogic* rl);
uint16_t orl_rig_logic_get_lod_count(const OrlRigLogic* rl);
OrlU16Slice orl_rig_logic_get_rbf_solver_indices_for_lod(const OrlRigLogic* rl, uint16_t lod);
OrlU16Slice orl_rig_logic_get_ml_operation_indices_for_lod(const OrlRigLogic* rl, uint16_t lod, uint16_t ml_type_index, uint16_t ml_op_set_index);
OrlU16Slice orl_rig_logic_get_blendshape_channel_indices_for_lod(const OrlRigLogic* rl, uint16_t lod);
OrlU16Slice orl_rig_logic_get_animated_map_indices_for_lod(const OrlRigLogic* rl, uint16_t lod);
OrlU16Slice orl_rig_logic_get_joint_indices_for_lod(const OrlRigLogic* rl, uint16_t lod);
OrlF32Slice orl_rig_logic_get_neutral_joint_values(const OrlRigLogic* rl);
OrlU16Slice orl_rig_logic_get_joint_variable_attribute_indices(const OrlRigLogic* rl, uint16_t lod);
uint16_t orl_rig_logic_get_joint_group_count(const OrlRigLogic* rl);
uint16_t orl_rig_logic_get_rbf_solver_count(const OrlRigLogic* rl);
uint16_t orl_rig_logic_get_twist_count(const OrlRigLogic* rl);
uint16_t orl_rig_logic_get_swing_count(const OrlRigLogic* rl);
uint16_t orl_rig_logic_get_mesh_count(const OrlRigLogic* rl);
uint16_t orl_rig_logic_get_mesh_region_count(const OrlRigLogic* rl, uint16_t mesh_index);
uint16_t orl_rig_logic_get_ml_type_count(const OrlRigLogic* rl);
uint16_t orl_rig_logic_get_ml_operation_set_count(const OrlRigLogic* rl, uint16_t ml_type_index);
uint16_t orl_rig_logic_get_ml_operation_count(const OrlRigLogic* rl, uint16_t ml_type_index, uint16_t ml_op_set_index);

void orl_rig_logic_map_gui_to_raw(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_map_raw_to_gui(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_calculate_ml_controls(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_calculate_ml_controls_indexed(const OrlRigLogic* rl, OrlRigInstance* inst, uint16_t ml_type, uint16_t ml_op_set, uint16_t ml_op);
void orl_rig_logic_calculate_rbf_controls(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_calculate_rbf_controls_indexed(const OrlRigLogic* rl, OrlRigInstance* inst, uint16_t solver_index);
void orl_rig_logic_calculate_psd_controls(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_calculate_joints(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_calculate_joints_group(const OrlRigLogic* rl, OrlRigInstance* inst, uint16_t joint_group_index);
void orl_rig_logic_calculate_blendshapes(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_calculate_animated_maps(const OrlRigLogic* rl, OrlRigInstance* inst);
void orl_rig_logic_calculate(const OrlRigLogic* rl, OrlRigInstance* inst);
OrlStats orl_rig_logic_collect_calculation_stats(const OrlRigLogic* rl, const OrlRigInstance* inst);

/* RigInstance */
OrlRigInstance* orl_rig_instance_create(OrlRigLogic* rl);
void orl_rig_instance_destroy(OrlRigInstance* inst);
uint16_t orl_rig_instance_get_lod(const OrlRigInstance* inst);
void orl_rig_instance_set_lod(OrlRigInstance* inst, uint16_t lod);

uint16_t orl_rig_instance_get_gui_control_count(const OrlRigInstance* inst);
float orl_rig_instance_get_gui_control(const OrlRigInstance* inst, uint16_t index);
void orl_rig_instance_set_gui_control(OrlRigInstance* inst, uint16_t index, float value);
OrlF32Slice orl_rig_instance_get_gui_control_values(const OrlRigInstance* inst);
void orl_rig_instance_set_gui_control_values(OrlRigInstance* inst, const float* values, size_t len);

uint16_t orl_rig_instance_get_raw_control_count(const OrlRigInstance* inst);
float orl_rig_instance_get_raw_control(const OrlRigInstance* inst, uint16_t index);
void orl_rig_instance_set_raw_control(OrlRigInstance* inst, uint16_t index, float value);
OrlF32Slice orl_rig_instance_get_raw_control_values(const OrlRigInstance* inst);
void orl_rig_instance_set_raw_control_values(OrlRigInstance* inst, const float* values, size_t len);

uint16_t orl_rig_instance_get_psd_control_count(const OrlRigInstance* inst);
float orl_rig_instance_get_psd_control(const OrlRigInstance* inst, uint16_t index);
OrlF32Slice orl_rig_instance_get_psd_control_values(const OrlRigInstance* inst);

uint16_t orl_rig_instance_get_ml_control_count(const OrlRigInstance* inst);
float orl_rig_instance_get_ml_control(const OrlRigInstance* inst, uint16_t index);
OrlF32Slice orl_rig_instance_get_ml_control_values(const OrlRigInstance* inst);
uint16_t orl_rig_instance_get_ml_type_count(const OrlRigInstance* inst);
uint16_t orl_rig_instance_get_ml_operation_set_count(const OrlRigInstance* inst, uint16_t ml_type_index);
uint16_t orl_rig_instance_get_ml_operation_count(const OrlRigInstance* inst, uint16_t ml_type_index, uint16_t ml_op_set_index);
OrlF32Slice orl_rig_instance_get_ml_mask_values(const OrlRigInstance* inst);
void orl_rig_instance_set_ml_mask_values(OrlRigInstance* inst, const float* values, size_t len);

uint16_t orl_rig_instance_get_rbf_control_count(const OrlRigInstance* inst);
float orl_rig_instance_get_rbf_control(const OrlRigInstance* inst, uint16_t index);
OrlF32Slice orl_rig_instance_get_rbf_control_values(const OrlRigInstance* inst);

OrlF32Slice orl_rig_instance_get_joint_outputs(const OrlRigInstance* inst);
OrlF32Slice orl_rig_instance_get_blendshape_outputs(const OrlRigInstance* inst);
OrlF32Slice orl_rig_instance_get_animated_map_outputs(const OrlRigInstance* inst);

#ifdef __cplusplus
}
#endif
