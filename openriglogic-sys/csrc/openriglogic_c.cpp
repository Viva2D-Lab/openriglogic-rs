#include "openriglogic_c.h"

#include <dna/BinaryStreamReader.h>
#include <dna/BinaryStreamWriter.h>
#include <dna/JSONStreamReader.h>
#include <dna/JSONStreamWriter.h>
#include <riglogic/RigLogic.h>
#include <riglogic/version/VersionInfo.h>
#include <trio/streams/FileStream.h>
#include <trio/streams/MemoryStream.h>

#include <algorithm>
#include <cstring>
#include <exception>
#include <string>
#include <vector>

struct OrlDnaReader {
    trio::BoundedIOStream* stream;
    bool is_memory_stream;
    bool is_json;
    dna::StreamReader* reader;
};

struct OrlDnaWriter {
    trio::BoundedIOStream* stream;
    bool is_memory_stream;
    bool is_json;
    dna::StreamWriter* writer;
};

struct OrlRigLogic {
    rl4::RigLogic* ptr;
};

struct OrlRigInstance {
    rl4::RigInstance* ptr;
};

namespace {

thread_local std::string g_last_error;

void set_last_error(const char* msg) {
    g_last_error = msg ? msg : "";
}

void clear_last_error() {
    g_last_error.clear();
}

OrlStringView to_sv(dna::StringView sv) {
    return OrlStringView{sv.data(), sv.size()};
}

OrlF32Slice to_f32(dna::ConstArrayView<float> v) {
    return OrlF32Slice{v.data(), v.size()};
}

OrlU16Slice to_u16(dna::ConstArrayView<std::uint16_t> v) {
    return OrlU16Slice{v.data(), v.size()};
}

OrlU32Slice to_u32(dna::ConstArrayView<std::uint32_t> v) {
    return OrlU32Slice{v.data(), v.size()};
}

dna::DataLayer decode_data_layer(uint8_t code) {
    switch (code) {
    case 0:
        return dna::DataLayer::All;
    case 1:
        return dna::DataLayer::Descriptor;
    case 2:
        return dna::DataLayer::Definition;
    case 3:
        return dna::DataLayer::Behavior;
    case 4:
        return dna::DataLayer::Geometry;
    case 5:
        return dna::DataLayer::GeometryWithoutBlendShapes;
    case 6:
        return dna::DataLayer::MachineLearnedBehavior;
    case 7:
        return dna::DataLayer::RBFBehavior;
    case 8:
        return dna::DataLayer::JointBehaviorMetadata;
    case 9:
        return dna::DataLayer::TwistSwingBehavior;
    default:
        return dna::DataLayer::All;
    }
}

dna::UnknownLayerPolicy decode_unknown_policy(uint8_t code) {
    return code == 1 ? dna::UnknownLayerPolicy::Ignore : dna::UnknownLayerPolicy::Preserve;
}

dna::Configuration decode_dna_load_config(const OrlDnaLoadConfig* cfg) {
    dna::Configuration out;
    if (!cfg) {
        return out;
    }
    out.layer = decode_data_layer(cfg->data_layer);
    out.unknownLayerPolicy = decode_unknown_policy(cfg->unknown_layer_policy);
    out.maxLOD = cfg->max_lod;
    out.minLOD = cfg->min_lod;
    if (cfg->lods_ptr && cfg->lods_len > 0) {
        out.lods = dna::ConstArrayView<std::uint16_t>{cfg->lods_ptr, cfg->lods_len};
    }
    out.coordinateSystemTransformPolicy = cfg->coordinate_system_transform_policy == 1
        ? dna::CoordinateSystemTransformPolicy::Transform
        : dna::CoordinateSystemTransformPolicy::Preserve;
    if (cfg->coordinate_system_transform_policy == 1) {
        out.coordinateSystem = dna::CoordinateSystem{
            static_cast<dna::Direction>(cfg->coordinate_system.x_axis),
            static_cast<dna::Direction>(cfg->coordinate_system.y_axis),
            static_cast<dna::Direction>(cfg->coordinate_system.z_axis),
        };
        out.rotationSequence = static_cast<dna::RotationSequence>(cfg->rotation_sequence);
        out.rotationSign = dna::RotationSign{
            static_cast<dna::RotationDirection>(cfg->rotation_sign.x),
            static_cast<dna::RotationDirection>(cfg->rotation_sign.y),
            static_cast<dna::RotationDirection>(cfg->rotation_sign.z),
        };
        out.faceWindingOrder = cfg->face_winding_order == 1
            ? dna::FaceWindingOrder::cw
            : dna::FaceWindingOrder::ccw;
    }
    return out;
}

rl4::Configuration decode_config(const OrlConfig* cfg) {
    rl4::Configuration out;
    if (!cfg) {
        return out;
    }
    switch (cfg->calculation_type) {
    case 0:
        out.calculationType = rl4::CalculationType::Scalar;
        break;
    case 1:
        out.calculationType = rl4::CalculationType::SSE;
        break;
    case 2:
        out.calculationType = rl4::CalculationType::AVX;
        break;
    case 3:
        out.calculationType = rl4::CalculationType::NEON;
        break;
    case 5:
        out.calculationType = rl4::CalculationType::AVX512F;
        break;
    default:
        out.calculationType = rl4::CalculationType::AnyVector;
        break;
    }
    out.floatingPointType = (cfg->floating_point_type == 0)
        ? rl4::FloatingPointType::Float
        : rl4::FloatingPointType::HalfFloat;
    out.floatingPointModel = (cfg->floating_point_model == 1)
        ? rl4::FloatingPointModel::Fast
        : rl4::FloatingPointModel::Precise;
    out.rotationType = (cfg->rotation_type == 4)
        ? rl4::RotationType::Quaternions
        : rl4::RotationType::EulerAngles;
    out.loadJoints = cfg->load_joints != 0;
    out.loadBlendShapes = cfg->load_blendshapes != 0;
    out.loadAnimatedMaps = cfg->load_animated_maps != 0;
    out.loadMachineLearnedBehavior = cfg->load_ml_behavior != 0;
    out.loadRBFBehavior = cfg->load_rbf_behavior != 0;
    out.loadTwistSwingBehavior = cfg->load_twist_swing_behavior != 0;
    out.translationPruningThreshold = cfg->translation_pruning_threshold;
    out.rotationPruningThreshold = cfg->rotation_pruning_threshold;
    out.scalePruningThreshold = cfg->scale_pruning_threshold;
    return out;
}

OrlConfig encode_config(const rl4::Configuration& cfg) {
    OrlConfig out;
    out.calculation_type = static_cast<uint8_t>(cfg.calculationType);
    out.floating_point_type = static_cast<uint8_t>(cfg.floatingPointType);
    out.floating_point_model = static_cast<uint8_t>(cfg.floatingPointModel);
    out.rotation_type = static_cast<uint8_t>(cfg.rotationType);
    out.load_joints = cfg.loadJoints ? 1 : 0;
    out.load_blendshapes = cfg.loadBlendShapes ? 1 : 0;
    out.load_animated_maps = cfg.loadAnimatedMaps ? 1 : 0;
    out.load_ml_behavior = cfg.loadMachineLearnedBehavior ? 1 : 0;
    out.load_rbf_behavior = cfg.loadRBFBehavior ? 1 : 0;
    out.load_twist_swing_behavior = cfg.loadTwistSwingBehavior ? 1 : 0;
    out.translation_pruning_threshold = cfg.translationPruningThreshold;
    out.rotation_pruning_threshold = cfg.rotationPruningThreshold;
    out.scale_pruning_threshold = cfg.scalePruningThreshold;
    return out;
}

void destroy_stream(trio::BoundedIOStream* stream, bool is_memory) {
    if (!stream) {
        return;
    }
    if (is_memory) {
        trio::MemoryStream::destroy(static_cast<trio::MemoryStream*>(stream));
    } else {
        trio::FileStream::destroy(static_cast<trio::FileStream*>(stream));
    }
}

}  // namespace

extern "C" {

OrlStringView orl_last_error(void) {
    return OrlStringView{g_last_error.c_str(), g_last_error.size()};
}

OrlStringView orl_version_string(void) {
    return to_sv(rl4::VersionInfo::getVersionString());
}

void orl_free_bytes(uint8_t* buf) {
    delete[] buf;
}

/* DNA Reader */

OrlDnaReader* orl_dna_reader_from_file(const char* path, const OrlDnaLoadConfig* config) {
    clear_last_error();
    if (!path) {
        set_last_error("DNA file path is null");
        return nullptr;
    }
    try {
        auto* stream = trio::FileStream::create(
            path,
            trio::FileStream::AccessMode::Read,
            trio::FileStream::OpenMode::Binary);
        if (!stream) {
            set_last_error("Failed to create FileStream");
            return nullptr;
        }
        stream->open();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        const auto dna_cfg = decode_dna_load_config(config);
        auto* reader = dna::BinaryStreamReader::create(stream, dna_cfg);
        if (!reader) {
            set_last_error("Failed to create BinaryStreamReader");
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        reader->read();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            dna::BinaryStreamReader::destroy(reader);
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        return new OrlDnaReader{stream, false, false, reader};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

OrlDnaReader* orl_dna_reader_from_bytes(const uint8_t* data, size_t len, const OrlDnaLoadConfig* config) {
    clear_last_error();
    if (!data || len == 0) {
        set_last_error("DNA byte buffer is empty");
        return nullptr;
    }
    try {
        auto* stream = trio::MemoryStream::create(len);
        if (!stream) {
            set_last_error("Failed to create MemoryStream");
            return nullptr;
        }
        stream->open();
        stream->write(reinterpret_cast<const char*>(data), len);
        stream->seek(0);
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            trio::MemoryStream::destroy(stream);
            return nullptr;
        }
        const auto dna_cfg = decode_dna_load_config(config);
        auto* reader = dna::BinaryStreamReader::create(stream, dna_cfg);
        if (!reader) {
            set_last_error("Failed to create BinaryStreamReader");
            trio::MemoryStream::destroy(stream);
            return nullptr;
        }
        reader->read();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            dna::BinaryStreamReader::destroy(reader);
            trio::MemoryStream::destroy(stream);
            return nullptr;
        }
        return new OrlDnaReader{stream, true, false, reader};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

OrlDnaReader* orl_dna_reader_from_json_file(const char* path) {
    clear_last_error();
    if (!path) {
        set_last_error("DNA JSON file path is null");
        return nullptr;
    }
    try {
        auto* stream = trio::FileStream::create(
            path,
            trio::FileStream::AccessMode::Read,
            trio::FileStream::OpenMode::Text);
        if (!stream) {
            set_last_error("Failed to create FileStream");
            return nullptr;
        }
        stream->open();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        auto* reader = dna::JSONStreamReader::create(stream);
        if (!reader) {
            set_last_error("Failed to create JSONStreamReader");
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        reader->read();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            dna::JSONStreamReader::destroy(reader);
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        return new OrlDnaReader{stream, false, true, reader};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

OrlDnaReader* orl_dna_reader_from_json_bytes(const uint8_t* data, size_t len) {
    clear_last_error();
    if (!data || len == 0) {
        set_last_error("DNA JSON buffer is empty");
        return nullptr;
    }
    try {
        auto* stream = trio::MemoryStream::create(len);
        if (!stream) {
            set_last_error("Failed to create MemoryStream");
            return nullptr;
        }
        stream->open();
        stream->write(reinterpret_cast<const char*>(data), len);
        stream->seek(0);
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            trio::MemoryStream::destroy(stream);
            return nullptr;
        }
        auto* reader = dna::JSONStreamReader::create(stream);
        if (!reader) {
            set_last_error("Failed to create JSONStreamReader");
            trio::MemoryStream::destroy(stream);
            return nullptr;
        }
        reader->read();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            dna::JSONStreamReader::destroy(reader);
            trio::MemoryStream::destroy(stream);
            return nullptr;
        }
        return new OrlDnaReader{stream, true, true, reader};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

void orl_dna_reader_destroy(OrlDnaReader* handle) {
    if (!handle) {
        return;
    }
    if (handle->reader) {
        if (handle->is_json) {
            dna::JSONStreamReader::destroy(static_cast<dna::JSONStreamReader*>(handle->reader));
        } else {
            dna::BinaryStreamReader::destroy(static_cast<dna::BinaryStreamReader*>(handle->reader));
        }
    }
    destroy_stream(handle->stream, handle->is_memory_stream);
    delete handle;
}

/* Header & Descriptor */
uint16_t orl_dna_get_file_format_generation(const OrlDnaReader* h) { return h ? h->reader->getFileFormatGeneration() : 0; }
uint16_t orl_dna_get_file_format_version(const OrlDnaReader* h) { return h ? h->reader->getFileFormatVersion() : 0; }
OrlStringView orl_dna_get_name(const OrlDnaReader* h) { return h ? to_sv(h->reader->getName()) : OrlStringView{nullptr, 0}; }
uint8_t orl_dna_get_archetype(const OrlDnaReader* h) { return h ? static_cast<uint8_t>(h->reader->getArchetype()) : 5; }
uint8_t orl_dna_get_gender(const OrlDnaReader* h) { return h ? static_cast<uint8_t>(h->reader->getGender()) : 2; }
uint16_t orl_dna_get_age(const OrlDnaReader* h) { return h ? h->reader->getAge() : 0; }
uint32_t orl_dna_get_metadata_count(const OrlDnaReader* h) { return h ? h->reader->getMetaDataCount() : 0; }
OrlStringView orl_dna_get_metadata_key(const OrlDnaReader* h, uint32_t i) { return h ? to_sv(h->reader->getMetaDataKey(i)) : OrlStringView{nullptr, 0}; }
OrlStringView orl_dna_get_metadata_value(const OrlDnaReader* h, const char* key) { return (h && key) ? to_sv(h->reader->getMetaDataValue(key)) : OrlStringView{nullptr, 0}; }
uint16_t orl_dna_get_lod_count(const OrlDnaReader* h) { return h ? h->reader->getLODCount() : 0; }
uint16_t orl_dna_get_db_max_lod(const OrlDnaReader* h) { return h ? h->reader->getDBMaxLOD() : 0; }
OrlStringView orl_dna_get_db_complexity(const OrlDnaReader* h) { return h ? to_sv(h->reader->getDBComplexity()) : OrlStringView{nullptr, 0}; }
OrlStringView orl_dna_get_db_name(const OrlDnaReader* h) { return h ? to_sv(h->reader->getDBName()) : OrlStringView{nullptr, 0}; }
uint8_t orl_dna_get_translation_unit(const OrlDnaReader* h) { return h ? static_cast<uint8_t>(h->reader->getTranslationUnit()) : 0; }
uint8_t orl_dna_get_rotation_unit(const OrlDnaReader* h) { return h ? static_cast<uint8_t>(h->reader->getRotationUnit()) : 0; }
OrlCoordinateSystem orl_dna_get_coordinate_system(const OrlDnaReader* h) {
    if (!h) return OrlCoordinateSystem{0, 0, 0};
    const auto cs = h->reader->getCoordinateSystem();
    return OrlCoordinateSystem{static_cast<uint8_t>(cs.x), static_cast<uint8_t>(cs.y), static_cast<uint8_t>(cs.z)};
}
uint8_t orl_dna_get_rotation_sequence(const OrlDnaReader* h) { return h ? static_cast<uint8_t>(h->reader->getRotationSequence()) : 0; }
OrlRotationSign orl_dna_get_rotation_sign(const OrlDnaReader* h) {
    if (!h) return OrlRotationSign{0, 0, 0};
    const auto rs = h->reader->getRotationSign();
    return OrlRotationSign{static_cast<uint8_t>(rs.x), static_cast<uint8_t>(rs.y), static_cast<uint8_t>(rs.z)};
}
uint8_t orl_dna_get_face_winding_order(const OrlDnaReader* h) { return h ? static_cast<uint8_t>(h->reader->getFaceWindingOrder()) : 0; }

/* Definition */
uint16_t orl_dna_get_gui_control_count(const OrlDnaReader* h) { return h ? h->reader->getGUIControlCount() : 0; }
OrlStringView orl_dna_get_gui_control_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getGUIControlName(i)) : OrlStringView{nullptr, 0}; }
uint16_t orl_dna_get_raw_control_count(const OrlDnaReader* h) { return h ? h->reader->getRawControlCount() : 0; }
OrlStringView orl_dna_get_raw_control_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getRawControlName(i)) : OrlStringView{nullptr, 0}; }
uint16_t orl_dna_get_joint_count(const OrlDnaReader* h) { return h ? h->reader->getJointCount() : 0; }
OrlStringView orl_dna_get_joint_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getJointName(i)) : OrlStringView{nullptr, 0}; }
OrlU16Slice orl_dna_get_joint_indices_for_lod(const OrlDnaReader* h, uint16_t lod) { return h ? to_u16(h->reader->getJointIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_joint_parent_index(const OrlDnaReader* h, uint16_t i) { return h ? h->reader->getJointParentIndex(i) : 0xFFFF; }
OrlVec3 orl_dna_get_neutral_joint_translation(const OrlDnaReader* h, uint16_t i) {
    if (!h) return OrlVec3{0.0f, 0.0f, 0.0f};
    const auto v = h->reader->getNeutralJointTranslation(i);
    return OrlVec3{v.x, v.y, v.z};
}
OrlVec3 orl_dna_get_neutral_joint_rotation(const OrlDnaReader* h, uint16_t i) {
    if (!h) return OrlVec3{0.0f, 0.0f, 0.0f};
    const auto v = h->reader->getNeutralJointRotation(i);
    return OrlVec3{v.x, v.y, v.z};
}
uint16_t orl_dna_get_blendshape_channel_count(const OrlDnaReader* h) { return h ? h->reader->getBlendShapeChannelCount() : 0; }
OrlStringView orl_dna_get_blendshape_channel_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getBlendShapeChannelName(i)) : OrlStringView{nullptr, 0}; }
OrlU16Slice orl_dna_get_blendshape_channel_indices_for_lod(const OrlDnaReader* h, uint16_t lod) { return h ? to_u16(h->reader->getBlendShapeChannelIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_animated_map_count(const OrlDnaReader* h) { return h ? h->reader->getAnimatedMapCount() : 0; }
OrlStringView orl_dna_get_animated_map_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getAnimatedMapName(i)) : OrlStringView{nullptr, 0}; }
OrlU16Slice orl_dna_get_animated_map_indices_for_lod(const OrlDnaReader* h, uint16_t lod) { return h ? to_u16(h->reader->getAnimatedMapIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_mesh_count(const OrlDnaReader* h) { return h ? h->reader->getMeshCount() : 0; }
OrlStringView orl_dna_get_mesh_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getMeshName(i)) : OrlStringView{nullptr, 0}; }
OrlU16Slice orl_dna_get_mesh_indices_for_lod(const OrlDnaReader* h, uint16_t lod) { return h ? to_u16(h->reader->getMeshIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_mesh_blendshape_channel_mapping_count(const OrlDnaReader* h) { return h ? h->reader->getMeshBlendShapeChannelMappingCount() : 0; }
OrlMeshBlendShapeChannelMapping orl_dna_get_mesh_blendshape_channel_mapping(const OrlDnaReader* h, uint16_t i) {
    if (!h) return OrlMeshBlendShapeChannelMapping{0, 0};
    const auto m = h->reader->getMeshBlendShapeChannelMapping(i);
    return OrlMeshBlendShapeChannelMapping{m.meshIndex, m.blendShapeChannelIndex};
}
OrlU16Slice orl_dna_get_mesh_blendshape_channel_mapping_indices_for_lod(const OrlDnaReader* h, uint16_t lod) {
    return h ? to_u16(h->reader->getMeshBlendShapeChannelMappingIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0};
}

/* Behavior */
OrlU16Slice orl_dna_get_gui_to_raw_input_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getGUIToRawInputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_gui_to_raw_output_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getGUIToRawOutputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_gui_to_raw_from_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getGUIToRawFromValues()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_gui_to_raw_to_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getGUIToRawToValues()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_gui_to_raw_slope_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getGUIToRawSlopeValues()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_gui_to_raw_cut_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getGUIToRawCutValues()) : OrlF32Slice{nullptr, 0}; }
uint16_t orl_dna_get_psd_count(const OrlDnaReader* h) { return h ? h->reader->getPSDCount() : 0; }
OrlU16Slice orl_dna_get_psd_row_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getPSDRowIndices()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_psd_column_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getPSDColumnIndices()) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_psd_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getPSDValues()) : OrlF32Slice{nullptr, 0}; }
uint16_t orl_dna_get_joint_row_count(const OrlDnaReader* h) { return h ? h->reader->getJointRowCount() : 0; }
uint16_t orl_dna_get_joint_column_count(const OrlDnaReader* h) { return h ? h->reader->getJointColumnCount() : 0; }
OrlU16Slice orl_dna_get_joint_variable_attribute_indices(const OrlDnaReader* h, uint16_t lod) { return h ? to_u16(h->reader->getJointVariableAttributeIndices(lod)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_joint_group_count(const OrlDnaReader* h) { return h ? h->reader->getJointGroupCount() : 0; }
OrlU16Slice orl_dna_get_joint_group_lods(const OrlDnaReader* h, uint16_t g) { return h ? to_u16(h->reader->getJointGroupLODs(g)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_joint_group_input_indices(const OrlDnaReader* h, uint16_t g) { return h ? to_u16(h->reader->getJointGroupInputIndices(g)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_joint_group_output_indices(const OrlDnaReader* h, uint16_t g) { return h ? to_u16(h->reader->getJointGroupOutputIndices(g)) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_joint_group_values(const OrlDnaReader* h, uint16_t g) { return h ? to_f32(h->reader->getJointGroupValues(g)) : OrlF32Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_joint_group_joint_indices(const OrlDnaReader* h, uint16_t g) { return h ? to_u16(h->reader->getJointGroupJointIndices(g)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_blendshape_channel_lods(const OrlDnaReader* h) { return h ? to_u16(h->reader->getBlendShapeChannelLODs()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_blendshape_channel_input_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getBlendShapeChannelInputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_blendshape_channel_output_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getBlendShapeChannelOutputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_animated_map_lods(const OrlDnaReader* h) { return h ? to_u16(h->reader->getAnimatedMapLODs()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_animated_map_input_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getAnimatedMapInputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_animated_map_output_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getAnimatedMapOutputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_animated_map_from_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getAnimatedMapFromValues()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_animated_map_to_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getAnimatedMapToValues()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_animated_map_slope_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getAnimatedMapSlopeValues()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_animated_map_cut_values(const OrlDnaReader* h) { return h ? to_f32(h->reader->getAnimatedMapCutValues()) : OrlF32Slice{nullptr, 0}; }

/* Geometry */
uint32_t orl_dna_get_vertex_position_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getVertexPositionCount(m) : 0; }
OrlF32Slice orl_dna_get_vertex_position_xs(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexPositionXs(m)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_vertex_position_ys(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexPositionYs(m)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_vertex_position_zs(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexPositionZs(m)) : OrlF32Slice{nullptr, 0}; }
uint32_t orl_dna_get_vertex_uv_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getVertexTextureCoordinateCount(m) : 0; }
OrlF32Slice orl_dna_get_vertex_uv_us(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexTextureCoordinateUs(m)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_vertex_uv_vs(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexTextureCoordinateVs(m)) : OrlF32Slice{nullptr, 0}; }
uint32_t orl_dna_get_vertex_normal_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getVertexNormalCount(m) : 0; }
OrlF32Slice orl_dna_get_vertex_normal_xs(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexNormalXs(m)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_vertex_normal_ys(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexNormalYs(m)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_vertex_normal_zs(const OrlDnaReader* h, uint16_t m) { return h ? to_f32(h->reader->getVertexNormalZs(m)) : OrlF32Slice{nullptr, 0}; }
uint32_t orl_dna_get_vertex_layout_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getVertexLayoutCount(m) : 0; }
OrlU32Slice orl_dna_get_vertex_layout_position_indices(const OrlDnaReader* h, uint16_t m) { return h ? to_u32(h->reader->getVertexLayoutPositionIndices(m)) : OrlU32Slice{nullptr, 0}; }
OrlU32Slice orl_dna_get_vertex_layout_uv_indices(const OrlDnaReader* h, uint16_t m) { return h ? to_u32(h->reader->getVertexLayoutTextureCoordinateIndices(m)) : OrlU32Slice{nullptr, 0}; }
OrlU32Slice orl_dna_get_vertex_layout_normal_indices(const OrlDnaReader* h, uint16_t m) { return h ? to_u32(h->reader->getVertexLayoutNormalIndices(m)) : OrlU32Slice{nullptr, 0}; }
uint32_t orl_dna_get_face_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getFaceCount(m) : 0; }
OrlU32Slice orl_dna_get_face_vertex_layout_indices(const OrlDnaReader* h, uint16_t m, uint32_t f) { return h ? to_u32(h->reader->getFaceVertexLayoutIndices(m, f)) : OrlU32Slice{nullptr, 0}; }
uint16_t orl_dna_get_max_influence_per_vertex(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getMaximumInfluencePerVertex(m) : 0; }
uint32_t orl_dna_get_skin_weights_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getSkinWeightsCount(m) : 0; }
OrlF32Slice orl_dna_get_skin_weights_values(const OrlDnaReader* h, uint16_t m, uint32_t v) { return h ? to_f32(h->reader->getSkinWeightsValues(m, v)) : OrlF32Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_skin_weights_joint_indices(const OrlDnaReader* h, uint16_t m, uint32_t v) { return h ? to_u16(h->reader->getSkinWeightsJointIndices(m, v)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_blendshape_target_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getBlendShapeTargetCount(m) : 0; }
uint16_t orl_dna_get_blendshape_channel_index(const OrlDnaReader* h, uint16_t m, uint16_t t) { return h ? h->reader->getBlendShapeChannelIndex(m, t) : 0; }
OrlU32Slice orl_dna_get_blendshape_target_vertex_indices(const OrlDnaReader* h, uint16_t m, uint16_t t) { return h ? to_u32(h->reader->getBlendShapeTargetVertexIndices(m, t)) : OrlU32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_blendshape_target_delta_xs(const OrlDnaReader* h, uint16_t m, uint16_t t) { return h ? to_f32(h->reader->getBlendShapeTargetDeltaXs(m, t)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_blendshape_target_delta_ys(const OrlDnaReader* h, uint16_t m, uint16_t t) { return h ? to_f32(h->reader->getBlendShapeTargetDeltaYs(m, t)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_blendshape_target_delta_zs(const OrlDnaReader* h, uint16_t m, uint16_t t) { return h ? to_f32(h->reader->getBlendShapeTargetDeltaZs(m, t)) : OrlF32Slice{nullptr, 0}; }

/* JointBehaviorMetadata */
uint8_t orl_dna_get_joint_translation_representation(const OrlDnaReader* h, uint16_t j) { return h ? static_cast<uint8_t>(h->reader->getJointTranslationRepresentation(j)) : 0; }
uint8_t orl_dna_get_joint_rotation_representation(const OrlDnaReader* h, uint16_t j) { return h ? static_cast<uint8_t>(h->reader->getJointRotationRepresentation(j)) : 0; }
uint8_t orl_dna_get_joint_scale_representation(const OrlDnaReader* h, uint16_t j) { return h ? static_cast<uint8_t>(h->reader->getJointScaleRepresentation(j)) : 0; }

/* TwistSwingBehavior */
uint16_t orl_dna_get_twist_count(const OrlDnaReader* h) { return h ? h->reader->getTwistCount() : 0; }
uint8_t orl_dna_get_twist_setup_axis(const OrlDnaReader* h, uint16_t i) { return h ? static_cast<uint8_t>(h->reader->getTwistSetupTwistAxis(i)) : 0; }
OrlU16Slice orl_dna_get_twist_input_control_indices(const OrlDnaReader* h, uint16_t i) { return h ? to_u16(h->reader->getTwistInputControlIndices(i)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_twist_output_joint_indices(const OrlDnaReader* h, uint16_t i) { return h ? to_u16(h->reader->getTwistOutputJointIndices(i)) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_twist_blend_weights(const OrlDnaReader* h, uint16_t i) { return h ? to_f32(h->reader->getTwistBlendWeights(i)) : OrlF32Slice{nullptr, 0}; }
uint16_t orl_dna_get_swing_count(const OrlDnaReader* h) { return h ? h->reader->getSwingCount() : 0; }
uint8_t orl_dna_get_swing_setup_axis(const OrlDnaReader* h, uint16_t i) { return h ? static_cast<uint8_t>(h->reader->getSwingSetupTwistAxis(i)) : 0; }
OrlU16Slice orl_dna_get_swing_input_control_indices(const OrlDnaReader* h, uint16_t i) { return h ? to_u16(h->reader->getSwingInputControlIndices(i)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_swing_output_joint_indices(const OrlDnaReader* h, uint16_t i) { return h ? to_u16(h->reader->getSwingOutputJointIndices(i)) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_swing_blend_weights(const OrlDnaReader* h, uint16_t i) { return h ? to_f32(h->reader->getSwingBlendWeights(i)) : OrlF32Slice{nullptr, 0}; }

/* RBFBehavior */
uint16_t orl_dna_get_rbf_pose_count(const OrlDnaReader* h) { return h ? h->reader->getRBFPoseCount() : 0; }
OrlStringView orl_dna_get_rbf_pose_name(const OrlDnaReader* h, uint16_t p) { return h ? to_sv(h->reader->getRBFPoseName(p)) : OrlStringView{nullptr, 0}; }
float orl_dna_get_rbf_pose_scale(const OrlDnaReader* h, uint16_t p) { return h ? h->reader->getRBFPoseScale(p) : 1.0f; }
OrlU16Slice orl_dna_get_rbf_pose_joint_output_indices(const OrlDnaReader* h, uint16_t p) { return h ? to_u16(h->reader->getRBFPoseJointOutputIndices(p)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_rbf_pose_blendshape_channel_output_indices(const OrlDnaReader* h, uint16_t p) { return h ? to_u16(h->reader->getRBFPoseBlendShapeChannelOutputIndices(p)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_rbf_pose_animated_map_output_indices(const OrlDnaReader* h, uint16_t p) { return h ? to_u16(h->reader->getRBFPoseAnimatedMapOutputIndices(p)) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_rbf_pose_joint_output_values(const OrlDnaReader* h, uint16_t p) { return h ? to_f32(h->reader->getRBFPoseJointOutputValues(p)) : OrlF32Slice{nullptr, 0}; }
uint16_t orl_dna_get_rbf_pose_control_count(const OrlDnaReader* h) { return h ? h->reader->getRBFPoseControlCount() : 0; }
OrlStringView orl_dna_get_rbf_pose_control_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getRBFPoseControlName(i)) : OrlStringView{nullptr, 0}; }
OrlU16Slice orl_dna_get_rbf_pose_input_control_indices(const OrlDnaReader* h, uint16_t p) { return h ? to_u16(h->reader->getRBFPoseInputControlIndices(p)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_rbf_pose_output_control_indices(const OrlDnaReader* h, uint16_t p) { return h ? to_u16(h->reader->getRBFPoseOutputControlIndices(p)) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_rbf_pose_output_control_weights(const OrlDnaReader* h, uint16_t p) { return h ? to_f32(h->reader->getRBFPoseOutputControlWeights(p)) : OrlF32Slice{nullptr, 0}; }
uint16_t orl_dna_get_rbf_solver_count(const OrlDnaReader* h) { return h ? h->reader->getRBFSolverCount() : 0; }
uint16_t orl_dna_get_rbf_solver_index_list_count(const OrlDnaReader* h) { return h ? h->reader->getRBFSolverIndexListCount() : 0; }
OrlStringView orl_dna_get_rbf_solver_name(const OrlDnaReader* h, uint16_t s) { return h ? to_sv(h->reader->getRBFSolverName(s)) : OrlStringView{nullptr, 0}; }
OrlU16Slice orl_dna_get_rbf_solver_indices_for_lod(const OrlDnaReader* h, uint16_t lod) { return h ? to_u16(h->reader->getRBFSolverIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_rbf_solver_raw_control_indices(const OrlDnaReader* h, uint16_t s) { return h ? to_u16(h->reader->getRBFSolverRawControlIndices(s)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_rbf_solver_pose_indices(const OrlDnaReader* h, uint16_t s) { return h ? to_u16(h->reader->getRBFSolverPoseIndices(s)) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_rbf_solver_raw_control_values(const OrlDnaReader* h, uint16_t s) { return h ? to_f32(h->reader->getRBFSolverRawControlValues(s)) : OrlF32Slice{nullptr, 0}; }
uint8_t orl_dna_get_rbf_solver_type(const OrlDnaReader* h, uint16_t s) { return h ? static_cast<uint8_t>(h->reader->getRBFSolverType(s)) : 0; }
float orl_dna_get_rbf_solver_radius(const OrlDnaReader* h, uint16_t s) { return h ? h->reader->getRBFSolverRadius(s) : 0.0f; }
uint8_t orl_dna_get_rbf_solver_automatic_radius(const OrlDnaReader* h, uint16_t s) { return h ? static_cast<uint8_t>(h->reader->getRBFSolverAutomaticRadius(s)) : 0; }
float orl_dna_get_rbf_solver_weight_threshold(const OrlDnaReader* h, uint16_t s) { return h ? h->reader->getRBFSolverWeightThreshold(s) : 0.0f; }
uint8_t orl_dna_get_rbf_solver_distance_method(const OrlDnaReader* h, uint16_t s) { return h ? static_cast<uint8_t>(h->reader->getRBFSolverDistanceMethod(s)) : 0; }
uint8_t orl_dna_get_rbf_solver_normalize_method(const OrlDnaReader* h, uint16_t s) { return h ? static_cast<uint8_t>(h->reader->getRBFSolverNormalizeMethod(s)) : 0; }
uint8_t orl_dna_get_rbf_solver_function_type(const OrlDnaReader* h, uint16_t s) { return h ? static_cast<uint8_t>(h->reader->getRBFSolverFunctionType(s)) : 0; }
uint8_t orl_dna_get_rbf_solver_twist_axis(const OrlDnaReader* h, uint16_t s) { return h ? static_cast<uint8_t>(h->reader->getRBFSolverTwistAxis(s)) : 0; }

/* MachineLearnedBehavior */
uint16_t orl_dna_get_ml_control_count(const OrlDnaReader* h) { return h ? h->reader->getMLControlCount() : 0; }
OrlStringView orl_dna_get_ml_control_name(const OrlDnaReader* h, uint16_t i) { return h ? to_sv(h->reader->getMLControlName(i)) : OrlStringView{nullptr, 0}; }
uint16_t orl_dna_get_neural_network_count(const OrlDnaReader* h) { return h ? h->reader->getNeuralNetworkCount() : 0; }
uint16_t orl_dna_get_neural_network_index_list_count(const OrlDnaReader* h) { return h ? h->reader->getNeuralNetworkIndexListCount() : 0; }
OrlU16Slice orl_dna_get_neural_network_indices_for_lod(const OrlDnaReader* h, uint16_t lod) { return h ? to_u16(h->reader->getNeuralNetworkIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_mesh_region_count(const OrlDnaReader* h, uint16_t m) { return h ? h->reader->getMeshRegionCount(m) : 0; }
OrlStringView orl_dna_get_mesh_region_name(const OrlDnaReader* h, uint16_t m, uint16_t r) { return h ? to_sv(h->reader->getMeshRegionName(m, r)) : OrlStringView{nullptr, 0}; }
OrlU16Slice orl_dna_get_neural_network_indices_for_mesh_region(const OrlDnaReader* h, uint16_t m, uint16_t r) { return h ? to_u16(h->reader->getNeuralNetworkIndicesForMeshRegion(m, r)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_neural_network_input_indices(const OrlDnaReader* h, uint16_t n) { return h ? to_u16(h->reader->getNeuralNetworkInputIndices(n)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_neural_network_output_indices(const OrlDnaReader* h, uint16_t n) { return h ? to_u16(h->reader->getNeuralNetworkOutputIndices(n)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_neural_network_layer_count(const OrlDnaReader* h, uint16_t n) { return h ? h->reader->getNeuralNetworkLayerCount(n) : 0; }
uint8_t orl_dna_get_neural_network_layer_activation_function(const OrlDnaReader* h, uint16_t n, uint16_t l) { return h ? static_cast<uint8_t>(h->reader->getNeuralNetworkLayerActivationFunction(n, l)) : 0; }
OrlF32Slice orl_dna_get_neural_network_layer_activation_params(const OrlDnaReader* h, uint16_t n, uint16_t l) { return h ? to_f32(h->reader->getNeuralNetworkLayerActivationFunctionParameters(n, l)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_neural_network_layer_biases(const OrlDnaReader* h, uint16_t n, uint16_t l) { return h ? to_f32(h->reader->getNeuralNetworkLayerBiases(n, l)) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_dna_get_neural_network_layer_weights(const OrlDnaReader* h, uint16_t n, uint16_t l) { return h ? to_f32(h->reader->getNeuralNetworkLayerWeights(n, l)) : OrlF32Slice{nullptr, 0}; }

/* MachineLearnedBehaviorExt */
uint16_t orl_dna_get_ml_type_count(const OrlDnaReader* h) { return h ? h->reader->getMLTypeCount() : 0; }
uint16_t orl_dna_get_ml_operation_set_count(const OrlDnaReader* h, uint16_t t) { return h ? h->reader->getMLOperationSetCount(t) : 0; }
uint16_t orl_dna_get_ml_operation_count(const OrlDnaReader* h, uint16_t t, uint16_t s) { return h ? h->reader->getMLOperationCount(t, s) : 0; }
uint8_t orl_dna_get_ml_operation_type(const OrlDnaReader* h, uint16_t t, uint16_t s, uint16_t o) { return h ? static_cast<uint8_t>(h->reader->getMLOperationType(t, s, o)) : 0; }
OrlU32Slice orl_dna_get_ml_operation_parameters(const OrlDnaReader* h, uint16_t t, uint16_t s, uint16_t o) { return h ? to_u32(h->reader->getMLOperationParameters(t, s, o)) : OrlU32Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_ml_operation_dep_op_set_indices(const OrlDnaReader* h, uint16_t t, uint16_t s, uint16_t o) { return h ? to_u16(h->reader->getMLOperationDependencyOperationSetIndices(t, s, o)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_ml_operation_dep_op_indices(const OrlDnaReader* h, uint16_t t, uint16_t s, uint16_t o) { return h ? to_u16(h->reader->getMLOperationDependencyOperationIndices(t, s, o)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_dna_get_ml_operation_index_list_count(const OrlDnaReader* h, uint16_t t, uint16_t s) { return h ? h->reader->getMLOperationIndexListCount(t, s) : 0; }
OrlU16Slice orl_dna_get_ml_operation_indices_for_lod(const OrlDnaReader* h, uint16_t t, uint16_t s, uint16_t lod) { return h ? to_u16(h->reader->getMLOperationIndicesForLOD(t, s, lod)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_ml_joints_input_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getMLJointsInputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_ml_joints_output_indices(const OrlDnaReader* h) { return h ? to_u16(h->reader->getMLJointsOutputIndices()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_ml_joints_parameter_keys(const OrlDnaReader* h) { return h ? to_u16(h->reader->getMLJointsParameterKeys()) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_dna_get_ml_joints_parameter_values(const OrlDnaReader* h) { return h ? to_u16(h->reader->getMLJointsParameterValues()) : OrlU16Slice{nullptr, 0}; }

/* DNA Writer */

OrlDnaWriter* orl_dna_writer_create_binary_file(const char* path) {
    clear_last_error();
    if (!path) {
        set_last_error("DNA output path is null");
        return nullptr;
    }
    try {
        auto* stream = trio::FileStream::create(
            path,
            trio::FileStream::AccessMode::Write,
            trio::FileStream::OpenMode::Binary);
        stream->open();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        auto* writer = dna::BinaryStreamWriter::create(stream);
        return new OrlDnaWriter{stream, false, false, writer};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

OrlDnaWriter* orl_dna_writer_create_binary_memory(void) {
    clear_last_error();
    try {
        auto* stream = trio::MemoryStream::create();
        stream->open();
        auto* writer = dna::BinaryStreamWriter::create(stream);
        return new OrlDnaWriter{stream, true, false, writer};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

OrlDnaWriter* orl_dna_writer_create_json_file(const char* path, uint32_t indent_width) {
    clear_last_error();
    if (!path) {
        set_last_error("DNA JSON output path is null");
        return nullptr;
    }
    try {
        auto* stream = trio::FileStream::create(
            path,
            trio::FileStream::AccessMode::Write,
            trio::FileStream::OpenMode::Text);
        stream->open();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            trio::FileStream::destroy(stream);
            return nullptr;
        }
        auto* writer = dna::JSONStreamWriter::create(stream, indent_width);
        return new OrlDnaWriter{stream, false, true, writer};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

OrlDnaWriter* orl_dna_writer_create_json_memory(uint32_t indent_width) {
    clear_last_error();
    try {
        auto* stream = trio::MemoryStream::create();
        stream->open();
        auto* writer = dna::JSONStreamWriter::create(stream, indent_width);
        return new OrlDnaWriter{stream, true, true, writer};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

void orl_dna_writer_destroy(OrlDnaWriter* handle) {
    if (!handle) {
        return;
    }
    if (handle->writer) {
        if (handle->is_json) {
            dna::JSONStreamWriter::destroy(static_cast<dna::JSONStreamWriter*>(handle->writer));
        } else {
            dna::BinaryStreamWriter::destroy(static_cast<dna::BinaryStreamWriter*>(handle->writer));
        }
    }
    destroy_stream(handle->stream, handle->is_memory_stream);
    delete handle;
}

int orl_dna_writer_write(OrlDnaWriter* handle) {
    clear_last_error();
    if (!handle || !handle->writer) {
        set_last_error("DNA writer is null");
        return 0;
    }
    try {
        handle->writer->write();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            return 0;
        }
        return 1;
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return 0;
    }
}

int orl_dna_writer_finish_memory(OrlDnaWriter* handle, uint8_t** out_buf, size_t* out_len) {
    clear_last_error();
    if (!handle || !handle->writer || !handle->is_memory_stream || !out_buf || !out_len) {
        set_last_error("Invalid memory DNA writer handle");
        return 0;
    }
    try {
        handle->writer->write();
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            return 0;
        }
        auto* mem = static_cast<trio::MemoryStream*>(handle->stream);
        const size_t sz = mem->size();
        auto* buf = new uint8_t[sz];
        mem->seek(0);
        mem->read(reinterpret_cast<char*>(buf), sz);
        *out_buf = buf;
        *out_len = sz;
        return 1;
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return 0;
    }
}

void orl_dna_writer_set_from(OrlDnaWriter* w, const OrlDnaReader* r, uint8_t data_layer, uint8_t unknown_layer_policy) {
    if (w && w->writer && r && r->reader) {
        w->writer->setFrom(r->reader, decode_data_layer(data_layer), decode_unknown_policy(unknown_layer_policy));
    }
}

/* Writer Header & Descriptor */
void orl_dna_writer_set_file_format_generation(OrlDnaWriter* w, uint16_t g) { if (w) w->writer->setFileFormatGeneration(g); }
void orl_dna_writer_set_file_format_version(OrlDnaWriter* w, uint16_t v) { if (w) w->writer->setFileFormatVersion(v); }
void orl_dna_writer_set_name(OrlDnaWriter* w, const char* name) { if (w && name) w->writer->setName(name); }
void orl_dna_writer_set_archetype(OrlDnaWriter* w, uint8_t a) { if (w) w->writer->setArchetype(static_cast<dna::Archetype>(a)); }
void orl_dna_writer_set_gender(OrlDnaWriter* w, uint8_t g) { if (w) w->writer->setGender(static_cast<dna::Gender>(g)); }
void orl_dna_writer_set_age(OrlDnaWriter* w, uint16_t age) { if (w) w->writer->setAge(age); }
void orl_dna_writer_clear_metadata(OrlDnaWriter* w) { if (w) w->writer->clearMetaData(); }
void orl_dna_writer_set_metadata(OrlDnaWriter* w, const char* k, const char* v) { if (w && k && v) w->writer->setMetaData(k, v); }
void orl_dna_writer_set_translation_unit(OrlDnaWriter* w, uint8_t u) { if (w) w->writer->setTranslationUnit(static_cast<dna::TranslationUnit>(u)); }
void orl_dna_writer_set_rotation_unit(OrlDnaWriter* w, uint8_t u) { if (w) w->writer->setRotationUnit(static_cast<dna::RotationUnit>(u)); }
void orl_dna_writer_set_coordinate_system(OrlDnaWriter* w, OrlCoordinateSystem cs) {
    if (w) {
        dna::CoordinateSystem out{
            static_cast<dna::Direction>(cs.x_axis),
            static_cast<dna::Direction>(cs.y_axis),
            static_cast<dna::Direction>(cs.z_axis),
        };
        w->writer->setCoordinateSystem(out);
    }
}
void orl_dna_writer_set_lod_count(OrlDnaWriter* w, uint16_t c) { if (w) w->writer->setLODCount(c); }
void orl_dna_writer_set_db_max_lod(OrlDnaWriter* w, uint16_t l) { if (w) w->writer->setDBMaxLOD(l); }
void orl_dna_writer_set_db_complexity(OrlDnaWriter* w, const char* s) { if (w && s) w->writer->setDBComplexity(s); }
void orl_dna_writer_set_db_name(OrlDnaWriter* w, const char* s) { if (w && s) w->writer->setDBName(s); }

/* Writer Definition */
void orl_dna_writer_set_gui_control_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setGUIControlName(i, n); }
void orl_dna_writer_set_raw_control_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setRawControlName(i, n); }
void orl_dna_writer_set_joint_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setJointName(i, n); }
void orl_dna_writer_set_joint_indices(OrlDnaWriter* w, uint16_t li, const uint16_t* p, uint16_t c) { if (w) w->writer->setJointIndices(li, p, c); }
void orl_dna_writer_set_lod_joint_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t li) { if (w) w->writer->setLODJointMapping(lod, li); }
void orl_dna_writer_set_joint_hierarchy(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setJointHierarchy(p, c); }
void orl_dna_writer_set_neutral_joint_translations(OrlDnaWriter* w, const OrlVec3* p, uint16_t c) {
    if (!w) return;
    std::vector<dna::Vector3> tmp(c);
    for (uint16_t i = 0; i < c; ++i) tmp[i] = {p[i].x, p[i].y, p[i].z};
    w->writer->setNeutralJointTranslations(tmp.data(), c);
}
void orl_dna_writer_set_neutral_joint_rotations(OrlDnaWriter* w, const OrlVec3* p, uint16_t c) {
    if (!w) return;
    std::vector<dna::Vector3> tmp(c);
    for (uint16_t i = 0; i < c; ++i) tmp[i] = {p[i].x, p[i].y, p[i].z};
    w->writer->setNeutralJointRotations(tmp.data(), c);
}
void orl_dna_writer_set_blendshape_channel_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setBlendShapeChannelName(i, n); }
void orl_dna_writer_set_blendshape_channel_indices(OrlDnaWriter* w, uint16_t li, const uint16_t* p, uint16_t c) { if (w) w->writer->setBlendShapeChannelIndices(li, p, c); }
void orl_dna_writer_set_lod_blendshape_channel_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t li) { if (w) w->writer->setLODBlendShapeChannelMapping(lod, li); }
void orl_dna_writer_set_animated_map_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setAnimatedMapName(i, n); }
void orl_dna_writer_set_animated_map_indices(OrlDnaWriter* w, uint16_t li, const uint16_t* p, uint16_t c) { if (w) w->writer->setAnimatedMapIndices(li, p, c); }
void orl_dna_writer_set_lod_animated_map_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t li) { if (w) w->writer->setLODAnimatedMapMapping(lod, li); }
void orl_dna_writer_set_mesh_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setMeshName(i, n); }
void orl_dna_writer_set_mesh_indices(OrlDnaWriter* w, uint16_t li, const uint16_t* p, uint16_t c) { if (w) w->writer->setMeshIndices(li, p, c); }
void orl_dna_writer_set_lod_mesh_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t li) { if (w) w->writer->setLODMeshMapping(lod, li); }
void orl_dna_writer_set_mesh_blendshape_channel_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t m, uint16_t ch) { if (w) w->writer->setMeshBlendShapeChannelMapping(lod, m, ch); }

/* Writer Behavior */
void orl_dna_writer_set_gui_to_raw_input_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setGUIToRawInputIndices(p, c); }
void orl_dna_writer_set_gui_to_raw_output_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setGUIToRawOutputIndices(p, c); }
void orl_dna_writer_set_gui_to_raw_from_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setGUIToRawFromValues(p, c); }
void orl_dna_writer_set_gui_to_raw_to_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setGUIToRawToValues(p, c); }
void orl_dna_writer_set_gui_to_raw_slope_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setGUIToRawSlopeValues(p, c); }
void orl_dna_writer_set_gui_to_raw_cut_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setGUIToRawCutValues(p, c); }
void orl_dna_writer_set_psd_count(OrlDnaWriter* w, uint16_t c) { if (w) w->writer->setPSDCount(c); }
void orl_dna_writer_set_psd_row_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setPSDRowIndices(p, c); }
void orl_dna_writer_set_psd_column_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setPSDColumnIndices(p, c); }
void orl_dna_writer_set_psd_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setPSDValues(p, c); }
void orl_dna_writer_set_joint_row_count(OrlDnaWriter* w, uint16_t c) { if (w) w->writer->setJointRowCount(c); }
void orl_dna_writer_set_joint_column_count(OrlDnaWriter* w, uint16_t c) { if (w) w->writer->setJointColumnCount(c); }
void orl_dna_writer_set_joint_group_lods(OrlDnaWriter* w, uint16_t g, const uint16_t* p, uint16_t c) { if (w) w->writer->setJointGroupLODs(g, p, c); }
void orl_dna_writer_set_joint_group_input_indices(OrlDnaWriter* w, uint16_t g, const uint16_t* p, uint16_t c) { if (w) w->writer->setJointGroupInputIndices(g, p, c); }
void orl_dna_writer_set_joint_group_output_indices(OrlDnaWriter* w, uint16_t g, const uint16_t* p, uint16_t c) { if (w) w->writer->setJointGroupOutputIndices(g, p, c); }
void orl_dna_writer_set_joint_group_values(OrlDnaWriter* w, uint16_t g, const float* p, uint32_t c) { if (w) w->writer->setJointGroupValues(g, p, c); }
void orl_dna_writer_set_joint_group_joint_indices(OrlDnaWriter* w, uint16_t g, const uint16_t* p, uint16_t c) { if (w) w->writer->setJointGroupJointIndices(g, p, c); }
void orl_dna_writer_set_blendshape_channel_lods(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setBlendShapeChannelLODs(p, c); }
void orl_dna_writer_set_blendshape_channel_input_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setBlendShapeChannelInputIndices(p, c); }
void orl_dna_writer_set_blendshape_channel_output_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setBlendShapeChannelOutputIndices(p, c); }
void orl_dna_writer_set_animated_map_lods(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setAnimatedMapLODs(p, c); }
void orl_dna_writer_set_animated_map_input_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setAnimatedMapInputIndices(p, c); }
void orl_dna_writer_set_animated_map_output_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setAnimatedMapOutputIndices(p, c); }
void orl_dna_writer_set_animated_map_from_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setAnimatedMapFromValues(p, c); }
void orl_dna_writer_set_animated_map_to_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setAnimatedMapToValues(p, c); }
void orl_dna_writer_set_animated_map_slope_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setAnimatedMapSlopeValues(p, c); }
void orl_dna_writer_set_animated_map_cut_values(OrlDnaWriter* w, const float* p, uint16_t c) { if (w) w->writer->setAnimatedMapCutValues(p, c); }

/* Writer Geometry */
void orl_dna_writer_set_vertex_positions(OrlDnaWriter* w, uint16_t m, const OrlVec3* p, uint32_t c) {
    if (!w) return;
    std::vector<dna::Position> tmp(c);
    for (uint32_t i = 0; i < c; ++i) tmp[i] = {p[i].x, p[i].y, p[i].z};
    w->writer->setVertexPositions(m, tmp.data(), c);
}
void orl_dna_writer_set_vertex_uvs(OrlDnaWriter* w, uint16_t m, const OrlTexCoord* p, uint32_t c) {
    if (!w) return;
    std::vector<dna::TextureCoordinate> tmp(c);
    for (uint32_t i = 0; i < c; ++i) tmp[i] = {p[i].u, p[i].v};
    w->writer->setVertexTextureCoordinates(m, tmp.data(), c);
}
void orl_dna_writer_set_vertex_normals(OrlDnaWriter* w, uint16_t m, const OrlVec3* p, uint32_t c) {
    if (!w) return;
    std::vector<dna::Normal> tmp(c);
    for (uint32_t i = 0; i < c; ++i) tmp[i] = {p[i].x, p[i].y, p[i].z};
    w->writer->setVertexNormals(m, tmp.data(), c);
}
void orl_dna_writer_set_vertex_layouts(OrlDnaWriter* w, uint16_t m, const OrlVertexLayout* p, uint32_t c) {
    if (!w) return;
    std::vector<dna::VertexLayout> tmp(c);
    for (uint32_t i = 0; i < c; ++i) tmp[i] = {p[i].position, p[i].texture_coordinate, p[i].normal};
    w->writer->setVertexLayouts(m, tmp.data(), c);
}
void orl_dna_writer_set_face_vertex_layout_indices(OrlDnaWriter* w, uint16_t m, uint32_t f, const uint32_t* p, uint32_t c) {
    if (w) w->writer->setFaceVertexLayoutIndices(m, f, p, c);
}
void orl_dna_writer_set_max_influence_per_vertex(OrlDnaWriter* w, uint16_t m, uint16_t max_inf) {
    if (w) w->writer->setMaximumInfluencePerVertex(m, max_inf);
}
void orl_dna_writer_set_skin_weights_values(OrlDnaWriter* w, uint16_t m, uint32_t v, const float* p, uint16_t c) {
    if (w) w->writer->setSkinWeightsValues(m, v, p, c);
}
void orl_dna_writer_set_skin_weights_joint_indices(OrlDnaWriter* w, uint16_t m, uint32_t v, const uint16_t* p, uint16_t c) {
    if (w) w->writer->setSkinWeightsJointIndices(m, v, p, c);
}
void orl_dna_writer_set_blendshape_channel_index(OrlDnaWriter* w, uint16_t m, uint16_t t, uint16_t ch) {
    if (w) w->writer->setBlendShapeChannelIndex(m, t, ch);
}
void orl_dna_writer_set_blendshape_target_deltas(OrlDnaWriter* w, uint16_t m, uint16_t t, const OrlVec3* p, uint32_t c) {
    if (!w) return;
    std::vector<dna::Delta> tmp(c);
    for (uint32_t i = 0; i < c; ++i) tmp[i] = {p[i].x, p[i].y, p[i].z};
    w->writer->setBlendShapeTargetDeltas(m, t, tmp.data(), c);
}
void orl_dna_writer_set_blendshape_target_vertex_indices(OrlDnaWriter* w, uint16_t m, uint16_t t, const uint32_t* p, uint32_t c) {
    if (w) w->writer->setBlendShapeTargetVertexIndices(m, t, p, c);
}

/* Writer JointBehaviorMetadata */
void orl_dna_writer_clear_joint_representations(OrlDnaWriter* w) { if (w) w->writer->clearJointRepresentations(); }
void orl_dna_writer_set_joint_translation_representation(OrlDnaWriter* w, uint16_t j, uint8_t r) { if (w) w->writer->setJointTranslationRepresentation(j, static_cast<dna::TranslationRepresentation>(r)); }
void orl_dna_writer_set_joint_rotation_representation(OrlDnaWriter* w, uint16_t j, uint8_t r) { if (w) w->writer->setJointRotationRepresentation(j, static_cast<dna::RotationRepresentation>(r)); }
void orl_dna_writer_set_joint_scale_representation(OrlDnaWriter* w, uint16_t j, uint8_t r) { if (w) w->writer->setJointScaleRepresentation(j, static_cast<dna::ScaleRepresentation>(r)); }

/* Writer TwistSwingBehavior */
void orl_dna_writer_clear_twists(OrlDnaWriter* w) { if (w) w->writer->clearTwists(); }
void orl_dna_writer_delete_twist(OrlDnaWriter* w, uint16_t i) { if (w) w->writer->deleteTwist(i); }
void orl_dna_writer_set_twist_setup_axis(OrlDnaWriter* w, uint16_t i, uint8_t a) { if (w) w->writer->setTwistSetupTwistAxis(i, static_cast<dna::TwistAxis>(a)); }
void orl_dna_writer_set_twist_input_control_indices(OrlDnaWriter* w, uint16_t i, const uint16_t* p, uint16_t c) { if (w) w->writer->setTwistInputControlIndices(i, p, c); }
void orl_dna_writer_set_twist_output_joint_indices(OrlDnaWriter* w, uint16_t i, const uint16_t* p, uint16_t c) { if (w) w->writer->setTwistOutputJointIndices(i, p, c); }
void orl_dna_writer_set_twist_blend_weights(OrlDnaWriter* w, uint16_t i, const float* p, uint16_t c) { if (w) w->writer->setTwistBlendWeights(i, p, c); }
void orl_dna_writer_clear_swings(OrlDnaWriter* w) { if (w) w->writer->clearSwings(); }
void orl_dna_writer_delete_swing(OrlDnaWriter* w, uint16_t i) { if (w) w->writer->deleteSwing(i); }
void orl_dna_writer_set_swing_setup_axis(OrlDnaWriter* w, uint16_t i, uint8_t a) { if (w) w->writer->setSwingSetupTwistAxis(i, static_cast<dna::TwistAxis>(a)); }
void orl_dna_writer_set_swing_input_control_indices(OrlDnaWriter* w, uint16_t i, const uint16_t* p, uint16_t c) { if (w) w->writer->setSwingInputControlIndices(i, p, c); }
void orl_dna_writer_set_swing_output_joint_indices(OrlDnaWriter* w, uint16_t i, const uint16_t* p, uint16_t c) { if (w) w->writer->setSwingOutputJointIndices(i, p, c); }
void orl_dna_writer_set_swing_blend_weights(OrlDnaWriter* w, uint16_t i, const float* p, uint16_t c) { if (w) w->writer->setSwingBlendWeights(i, p, c); }

/* Writer RBFBehavior */
void orl_dna_writer_clear_rbf_poses(OrlDnaWriter* w) { if (w) w->writer->clearRBFPoses(); }
void orl_dna_writer_set_rbf_pose_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setRBFPoseName(i, n); }
void orl_dna_writer_set_rbf_pose_scale(OrlDnaWriter* w, uint16_t i, float s) { if (w) w->writer->setRBFPoseScale(i, s); }
void orl_dna_writer_clear_rbf_pose_control_names(OrlDnaWriter* w) { if (w) w->writer->clearRBFPoseControlNames(); }
void orl_dna_writer_set_rbf_pose_control_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setRBFPoseControlName(i, n); }
void orl_dna_writer_set_rbf_pose_input_control_indices(OrlDnaWriter* w, uint16_t i, const uint16_t* p, uint16_t c) { if (w) w->writer->setRBFPoseInputControlIndices(i, p, c); }
void orl_dna_writer_set_rbf_pose_output_control_indices(OrlDnaWriter* w, uint16_t i, const uint16_t* p, uint16_t c) { if (w) w->writer->setRBFPoseOutputControlIndices(i, p, c); }
void orl_dna_writer_set_rbf_pose_output_control_weights(OrlDnaWriter* w, uint16_t i, const float* p, uint16_t c) { if (w) w->writer->setRBFPoseOutputControlWeights(i, p, c); }
void orl_dna_writer_clear_rbf_solvers(OrlDnaWriter* w) { if (w) w->writer->clearRBFSolvers(); }
void orl_dna_writer_clear_rbf_solver_indices(OrlDnaWriter* w) { if (w) w->writer->clearRBFSolverIndices(); }
void orl_dna_writer_set_rbf_solver_indices(OrlDnaWriter* w, uint16_t li, const uint16_t* p, uint16_t c) { if (w) w->writer->setRBFSolverIndices(li, p, c); }
void orl_dna_writer_clear_lod_rbf_solver_mappings(OrlDnaWriter* w) { if (w) w->writer->clearLODRBFSolverMappings(); }
void orl_dna_writer_set_lod_rbf_solver_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t li) { if (w) w->writer->setLODRBFSolverMapping(lod, li); }
void orl_dna_writer_set_rbf_solver_name(OrlDnaWriter* w, uint16_t s, const char* n) { if (w && n) w->writer->setRBFSolverName(s, n); }
void orl_dna_writer_set_rbf_solver_raw_control_indices(OrlDnaWriter* w, uint16_t s, const uint16_t* p, uint16_t c) { if (w) w->writer->setRBFSolverRawControlIndices(s, p, c); }
void orl_dna_writer_set_rbf_solver_pose_indices(OrlDnaWriter* w, uint16_t s, const uint16_t* p, uint16_t c) { if (w) w->writer->setRBFSolverPoseIndices(s, p, c); }
void orl_dna_writer_set_rbf_solver_raw_control_values(OrlDnaWriter* w, uint16_t s, const float* p, uint16_t c) { if (w) w->writer->setRBFSolverRawControlValues(s, p, c); }
void orl_dna_writer_set_rbf_solver_type(OrlDnaWriter* w, uint16_t s, uint8_t t) { if (w) w->writer->setRBFSolverType(s, static_cast<dna::RBFSolverType>(t)); }
void orl_dna_writer_set_rbf_solver_radius(OrlDnaWriter* w, uint16_t s, float r) { if (w) w->writer->setRBFSolverRadius(s, r); }
void orl_dna_writer_set_rbf_solver_automatic_radius(OrlDnaWriter* w, uint16_t s, uint8_t a) { if (w) w->writer->setRBFSolverAutomaticRadius(s, static_cast<dna::AutomaticRadius>(a)); }
void orl_dna_writer_set_rbf_solver_weight_threshold(OrlDnaWriter* w, uint16_t s, float th) { if (w) w->writer->setRBFSolverWeightThreshold(s, th); }
void orl_dna_writer_set_rbf_solver_distance_method(OrlDnaWriter* w, uint16_t s, uint8_t m) { if (w) w->writer->setRBFSolverDistanceMethod(s, static_cast<dna::RBFDistanceMethod>(m)); }
void orl_dna_writer_set_rbf_solver_normalize_method(OrlDnaWriter* w, uint16_t s, uint8_t m) { if (w) w->writer->setRBFSolverNormalizeMethod(s, static_cast<dna::RBFNormalizeMethod>(m)); }
void orl_dna_writer_set_rbf_solver_function_type(OrlDnaWriter* w, uint16_t s, uint8_t f) { if (w) w->writer->setRBFSolverFunctionType(s, static_cast<dna::RBFFunctionType>(f)); }
void orl_dna_writer_set_rbf_solver_twist_axis(OrlDnaWriter* w, uint16_t s, uint8_t a) { if (w) w->writer->setRBFSolverTwistAxis(s, static_cast<dna::TwistAxis>(a)); }

/* Writer MachineLearnedBehavior */
void orl_dna_writer_clear_ml_control_names(OrlDnaWriter* w) { if (w) w->writer->clearMLControlNames(); }
void orl_dna_writer_set_ml_control_name(OrlDnaWriter* w, uint16_t i, const char* n) { if (w && n) w->writer->setMLControlName(i, n); }
void orl_dna_writer_clear_neural_networks(OrlDnaWriter* w) { if (w) w->writer->clearNeuralNetworks(); }
void orl_dna_writer_clear_neural_network_indices(OrlDnaWriter* w) { if (w) w->writer->clearNeuralNetworkIndices(); }
void orl_dna_writer_set_neural_network_indices(OrlDnaWriter* w, uint16_t li, const uint16_t* p, uint16_t c) { if (w) w->writer->setNeuralNetworkIndices(li, p, c); }
void orl_dna_writer_clear_lod_neural_network_mappings(OrlDnaWriter* w) { if (w) w->writer->clearLODNeuralNetworkMappings(); }
void orl_dna_writer_set_lod_neural_network_mapping(OrlDnaWriter* w, uint16_t lod, uint16_t li) { if (w) w->writer->setLODNeuralNetworkMapping(lod, li); }
void orl_dna_writer_clear_mesh_region_names(OrlDnaWriter* w) { if (w) w->writer->clearMeshRegionNames(); }
void orl_dna_writer_clear_mesh_region_names_for_mesh(OrlDnaWriter* w, uint16_t m) { if (w) w->writer->clearMeshRegionNames(m); }
void orl_dna_writer_set_mesh_region_name(OrlDnaWriter* w, uint16_t m, uint16_t r, const char* n) { if (w && n) w->writer->setMeshRegionName(m, r, n); }
void orl_dna_writer_clear_neural_network_indices_per_mesh_region(OrlDnaWriter* w) { if (w) w->writer->clearNeuralNetworkIndicesPerMeshRegion(); }
void orl_dna_writer_set_neural_network_indices_for_mesh_region(OrlDnaWriter* w, uint16_t m, uint16_t r, const uint16_t* p, uint16_t c) { if (w) w->writer->setNeuralNetworkIndicesForMeshRegion(m, r, p, c); }
void orl_dna_writer_delete_neural_network(OrlDnaWriter* w, uint16_t n) { if (w) w->writer->deleteNeuralNetwork(n); }
void orl_dna_writer_set_neural_network_input_indices(OrlDnaWriter* w, uint16_t n, const uint16_t* p, uint16_t c) { if (w) w->writer->setNeuralNetworkInputIndices(n, p, c); }
void orl_dna_writer_set_neural_network_output_indices(OrlDnaWriter* w, uint16_t n, const uint16_t* p, uint16_t c) { if (w) w->writer->setNeuralNetworkOutputIndices(n, p, c); }
void orl_dna_writer_clear_neural_network_layers(OrlDnaWriter* w, uint16_t n) { if (w) w->writer->clearNeuralNetworkLayers(n); }
void orl_dna_writer_set_neural_network_layer_activation_function(OrlDnaWriter* w, uint16_t n, uint16_t l, uint8_t f) { if (w) w->writer->setNeuralNetworkLayerActivationFunction(n, l, static_cast<dna::ActivationFunction>(f)); }
void orl_dna_writer_set_neural_network_layer_activation_params(OrlDnaWriter* w, uint16_t n, uint16_t l, const float* p, uint16_t c) { if (w) w->writer->setNeuralNetworkLayerActivationFunctionParameters(n, l, p, c); }
void orl_dna_writer_set_neural_network_layer_biases(OrlDnaWriter* w, uint16_t n, uint16_t l, const float* p, uint32_t c) { if (w) w->writer->setNeuralNetworkLayerBiases(n, l, p, c); }
void orl_dna_writer_set_neural_network_layer_weights(OrlDnaWriter* w, uint16_t n, uint16_t l, const float* p, uint32_t c) { if (w) w->writer->setNeuralNetworkLayerWeights(n, l, p, c); }

/* Writer MachineLearnedBehaviorExt */
void orl_dna_writer_clear_ml_ext_data(OrlDnaWriter* w) { if (w) w->writer->clearMLExtData(); }
void orl_dna_writer_clear_ml_operation_sets(OrlDnaWriter* w, uint16_t t) { if (w) w->writer->clearMLOperationSets(t); }
void orl_dna_writer_clear_ml_operations(OrlDnaWriter* w, uint16_t t, uint16_t s) { if (w) w->writer->clearMLOperations(t, s); }
void orl_dna_writer_set_ml_operation_type(OrlDnaWriter* w, uint16_t t, uint16_t s, uint16_t o, uint8_t ty) { if (w) w->writer->setMLOperationType(t, s, o, static_cast<dna::MachineLearnedBehaviorOperationType>(ty)); }
void orl_dna_writer_set_ml_operation_parameters(OrlDnaWriter* w, uint16_t t, uint16_t s, uint16_t o, const uint32_t* p, uint16_t c) { if (w) w->writer->setMLOperationParameters(t, s, o, p, c); }
void orl_dna_writer_set_ml_operation_dep_op_set_indices(OrlDnaWriter* w, uint16_t t, uint16_t s, uint16_t o, const uint16_t* p, uint16_t c) { if (w) w->writer->setMLOperationDependencyOperationSetIndices(t, s, o, p, c); }
void orl_dna_writer_set_ml_operation_dep_op_indices(OrlDnaWriter* w, uint16_t t, uint16_t s, uint16_t o, const uint16_t* p, uint16_t c) { if (w) w->writer->setMLOperationDependencyOperationIndices(t, s, o, p, c); }
void orl_dna_writer_clear_ml_operation_indices_and_lod_mappings(OrlDnaWriter* w) { if (w) w->writer->clearMLOperationIndicesAndLODMappings(); }
void orl_dna_writer_clear_ml_operation_indices(OrlDnaWriter* w, uint16_t t, uint16_t s) { if (w) w->writer->clearMLOperationIndices(t, s); }
void orl_dna_writer_clear_lod_ml_operation_mappings(OrlDnaWriter* w, uint16_t t, uint16_t s) { if (w) w->writer->clearLODMLOperationMappings(t, s); }
void orl_dna_writer_set_ml_operation_indices(OrlDnaWriter* w, uint16_t t, uint16_t s, uint16_t li, const uint16_t* p, uint16_t c) { if (w) w->writer->setMLOperationIndices(t, s, li, p, c); }
void orl_dna_writer_set_lod_ml_operation_mapping(OrlDnaWriter* w, uint16_t t, uint16_t s, uint16_t lod, uint16_t li) { if (w) w->writer->setLODMLOperationMapping(t, s, lod, li); }
void orl_dna_writer_set_ml_joints_input_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setMLJointsInputIndices(p, c); }
void orl_dna_writer_set_ml_joints_output_indices(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setMLJointsOutputIndices(p, c); }
void orl_dna_writer_set_ml_joints_parameter_keys(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setMLJointsParameterKeys(p, c); }
void orl_dna_writer_set_ml_joints_parameter_values(OrlDnaWriter* w, const uint16_t* p, uint16_t c) { if (w) w->writer->setMLJointsParameterValues(p, c); }

/* RigLogic */

OrlRigLogic* orl_rig_logic_create(const OrlDnaReader* reader, const OrlConfig* config) {
    clear_last_error();
    if (!reader || !reader->reader) {
        set_last_error("DNA reader is null");
        return nullptr;
    }
    try {
        const auto cfg = decode_config(config);
        auto* rl = rl4::RigLogic::create(reader->reader, cfg);
        if (!rl) {
            set_last_error(rl4::Status::isOk() ? "RigLogic::create returned nullptr" : rl4::Status::get().message);
            return nullptr;
        }
        return new OrlRigLogic{rl};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

OrlRigLogic* orl_rig_logic_restore(const uint8_t* data, size_t len) {
    clear_last_error();
    if (!data || len == 0) {
        set_last_error("Snapshot buffer is empty");
        return nullptr;
    }
    try {
        auto* stream = trio::MemoryStream::create(len);
        stream->open();
        stream->write(reinterpret_cast<const char*>(data), len);
        stream->seek(0);
        auto* rl = rl4::RigLogic::restore(stream);
        trio::MemoryStream::destroy(stream);
        if (!rl) {
            set_last_error(rl4::Status::isOk() ? "RigLogic::restore returned nullptr" : rl4::Status::get().message);
            return nullptr;
        }
        return new OrlRigLogic{rl};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

int orl_rig_logic_dump(const OrlRigLogic* rl, uint8_t** out_buf, size_t* out_len) {
    clear_last_error();
    if (!rl || !rl->ptr || !out_buf || !out_len) {
        set_last_error("Invalid RigLogic dump arguments");
        return 0;
    }
    try {
        auto* stream = trio::MemoryStream::create();
        stream->open();
        rl->ptr->dump(stream);
        if (!rl4::Status::isOk()) {
            set_last_error(rl4::Status::get().message);
            trio::MemoryStream::destroy(stream);
            return 0;
        }
        const size_t sz = stream->size();
        auto* buf = new uint8_t[sz];
        stream->seek(0);
        stream->read(reinterpret_cast<char*>(buf), sz);
        trio::MemoryStream::destroy(stream);
        *out_buf = buf;
        *out_len = sz;
        return 1;
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return 0;
    }
}

void orl_rig_logic_destroy(OrlRigLogic* rl) {
    if (!rl) return;
    if (rl->ptr) rl4::RigLogic::destroy(rl->ptr);
    delete rl;
}

OrlConfig orl_rig_logic_get_configuration(const OrlRigLogic* rl) {
    return (rl && rl->ptr) ? encode_config(rl->ptr->getConfiguration()) : encode_config(rl4::Configuration{});
}
uint16_t orl_rig_logic_get_lod_count(const OrlRigLogic* rl) { return (rl && rl->ptr) ? rl->ptr->getLODCount() : 0; }
OrlU16Slice orl_rig_logic_get_rbf_solver_indices_for_lod(const OrlRigLogic* rl, uint16_t lod) { return (rl && rl->ptr) ? to_u16(rl->ptr->getRBFSolverIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_rig_logic_get_ml_operation_indices_for_lod(const OrlRigLogic* rl, uint16_t lod, uint16_t t, uint16_t s) { return (rl && rl->ptr) ? to_u16(rl->ptr->getMLOperationIndicesForLOD(lod, t, s)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_rig_logic_get_blendshape_channel_indices_for_lod(const OrlRigLogic* rl, uint16_t lod) { return (rl && rl->ptr) ? to_u16(rl->ptr->getBlendShapeChannelIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_rig_logic_get_animated_map_indices_for_lod(const OrlRigLogic* rl, uint16_t lod) { return (rl && rl->ptr) ? to_u16(rl->ptr->getAnimatedMapIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
OrlU16Slice orl_rig_logic_get_joint_indices_for_lod(const OrlRigLogic* rl, uint16_t lod) { return (rl && rl->ptr) ? to_u16(rl->ptr->getJointIndicesForLOD(lod)) : OrlU16Slice{nullptr, 0}; }
OrlF32Slice orl_rig_logic_get_neutral_joint_values(const OrlRigLogic* rl) { return (rl && rl->ptr) ? to_f32(rl->ptr->getNeutralJointValues()) : OrlF32Slice{nullptr, 0}; }
OrlU16Slice orl_rig_logic_get_joint_variable_attribute_indices(const OrlRigLogic* rl, uint16_t lod) { return (rl && rl->ptr) ? to_u16(rl->ptr->getJointVariableAttributeIndices(lod)) : OrlU16Slice{nullptr, 0}; }
uint16_t orl_rig_logic_get_joint_group_count(const OrlRigLogic* rl) { return (rl && rl->ptr) ? rl->ptr->getJointGroupCount() : 0; }
uint16_t orl_rig_logic_get_rbf_solver_count(const OrlRigLogic* rl) { return (rl && rl->ptr) ? rl->ptr->getRBFSolverCount() : 0; }
uint16_t orl_rig_logic_get_twist_count(const OrlRigLogic* rl) { return (rl && rl->ptr) ? rl->ptr->getTwistCount() : 0; }
uint16_t orl_rig_logic_get_swing_count(const OrlRigLogic* rl) { return (rl && rl->ptr) ? rl->ptr->getSwingCount() : 0; }
uint16_t orl_rig_logic_get_mesh_count(const OrlRigLogic* rl) { return (rl && rl->ptr) ? rl->ptr->getMeshCount() : 0; }
uint16_t orl_rig_logic_get_mesh_region_count(const OrlRigLogic* rl, uint16_t m) { return (rl && rl->ptr) ? rl->ptr->getMeshRegionCount(m) : 0; }
uint16_t orl_rig_logic_get_ml_type_count(const OrlRigLogic* rl) { return (rl && rl->ptr) ? rl->ptr->getMLTypeCount() : 0; }
uint16_t orl_rig_logic_get_ml_operation_set_count(const OrlRigLogic* rl, uint16_t t) { return (rl && rl->ptr) ? rl->ptr->getMLOperationSetCount(t) : 0; }
uint16_t orl_rig_logic_get_ml_operation_count(const OrlRigLogic* rl, uint16_t t, uint16_t s) { return (rl && rl->ptr) ? rl->ptr->getMLOperationCount(t, s) : 0; }

void orl_rig_logic_map_gui_to_raw(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->mapGUIToRawControls(inst->ptr); }
void orl_rig_logic_map_raw_to_gui(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->mapRawToGUIControls(inst->ptr); }
void orl_rig_logic_calculate_ml_controls(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateMLControls(inst->ptr); }
void orl_rig_logic_calculate_ml_controls_indexed(const OrlRigLogic* rl, OrlRigInstance* inst, uint16_t t, uint16_t s, uint16_t o) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateMLControls(inst->ptr, t, s, o); }
void orl_rig_logic_calculate_rbf_controls(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateRBFControls(inst->ptr); }
void orl_rig_logic_calculate_rbf_controls_indexed(const OrlRigLogic* rl, OrlRigInstance* inst, uint16_t s) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateRBFControls(inst->ptr, s); }
void orl_rig_logic_calculate_psd_controls(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculatePSDControls(inst->ptr); }
void orl_rig_logic_calculate_joints(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateJoints(inst->ptr); }
void orl_rig_logic_calculate_joints_group(const OrlRigLogic* rl, OrlRigInstance* inst, uint16_t g) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateJoints(inst->ptr, g); }
void orl_rig_logic_calculate_blendshapes(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateBlendShapes(inst->ptr); }
void orl_rig_logic_calculate_animated_maps(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculateAnimatedMaps(inst->ptr); }
void orl_rig_logic_calculate(const OrlRigLogic* rl, OrlRigInstance* inst) { if (rl && rl->ptr && inst && inst->ptr) rl->ptr->calculate(inst->ptr); }
OrlStats orl_rig_logic_collect_calculation_stats(const OrlRigLogic* rl, const OrlRigInstance* inst) {
    OrlStats out{};
    if (rl && rl->ptr && inst && inst->ptr) {
        rl4::Stats st{};
        rl->ptr->collectCalculationStats(inst->ptr, &st);
        out.calculation_type = static_cast<uint8_t>(st.calculationType);
        out.floating_point_type = static_cast<uint8_t>(st.floatingPointType);
        out.floating_point_model = static_cast<uint8_t>(st.floatingPointModel);
        out.rbf_solver_count = st.rbfSolverCount;
        out.ml_operation_count = st.mlOperationCount;
        out.psd_count = st.psdCount;
        out.blendshape_channel_count = st.blendShapeChannelCount;
        out.animated_map_count = st.animatedMapCount;
        out.joint_count = st.jointCount;
        out.joint_delta_value_count = st.jointDeltaValueCount;
    }
    return out;
}

/* RigInstance */

OrlRigInstance* orl_rig_instance_create(OrlRigLogic* rl) {
    clear_last_error();
    if (!rl || !rl->ptr) {
        set_last_error("RigLogic pointer is null");
        return nullptr;
    }
    try {
        auto* inst = rl4::RigInstance::create(rl->ptr);
        if (!inst) {
            set_last_error("RigInstance::create returned nullptr");
            return nullptr;
        }
        return new OrlRigInstance{inst};
    } catch (const std::exception& e) {
        set_last_error(e.what());
        return nullptr;
    }
}

void orl_rig_instance_destroy(OrlRigInstance* inst) {
    if (!inst) return;
    if (inst->ptr) rl4::RigInstance::destroy(inst->ptr);
    delete inst;
}

uint16_t orl_rig_instance_get_lod(const OrlRigInstance* i) { return (i && i->ptr) ? i->ptr->getLOD() : 0; }
void orl_rig_instance_set_lod(OrlRigInstance* i, uint16_t lod) { if (i && i->ptr) i->ptr->setLOD(lod); }

uint16_t orl_rig_instance_get_gui_control_count(const OrlRigInstance* i) { return (i && i->ptr) ? i->ptr->getGUIControlCount() : 0; }
float orl_rig_instance_get_gui_control(const OrlRigInstance* i, uint16_t idx) { return (i && i->ptr) ? i->ptr->getGUIControl(idx) : 0.0f; }
void orl_rig_instance_set_gui_control(OrlRigInstance* i, uint16_t idx, float v) { if (i && i->ptr) i->ptr->setGUIControl(idx, v); }
OrlF32Slice orl_rig_instance_get_gui_control_values(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getGUIControlValues()) : OrlF32Slice{nullptr, 0}; }
void orl_rig_instance_set_gui_control_values(OrlRigInstance* i, const float* vals, size_t len) {
    if (!i || !i->ptr || !vals) return;
    auto dst = i->ptr->getGUIControlValues();
    const size_t n = std::min(len, dst.size());
    std::memcpy(dst.data(), vals, n * sizeof(float));
}

uint16_t orl_rig_instance_get_raw_control_count(const OrlRigInstance* i) { return (i && i->ptr) ? i->ptr->getRawControlCount() : 0; }
float orl_rig_instance_get_raw_control(const OrlRigInstance* i, uint16_t idx) { return (i && i->ptr) ? i->ptr->getRawControl(idx) : 0.0f; }
void orl_rig_instance_set_raw_control(OrlRigInstance* i, uint16_t idx, float v) { if (i && i->ptr) i->ptr->setRawControl(idx, v); }
OrlF32Slice orl_rig_instance_get_raw_control_values(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getRawControlValues()) : OrlF32Slice{nullptr, 0}; }
void orl_rig_instance_set_raw_control_values(OrlRigInstance* i, const float* vals, size_t len) {
    if (!i || !i->ptr || !vals) return;
    auto dst = i->ptr->getRawControlValues();
    const size_t n = std::min(len, dst.size());
    std::memcpy(dst.data(), vals, n * sizeof(float));
}

uint16_t orl_rig_instance_get_psd_control_count(const OrlRigInstance* i) { return (i && i->ptr) ? i->ptr->getPSDControlCount() : 0; }
float orl_rig_instance_get_psd_control(const OrlRigInstance* i, uint16_t idx) { return (i && i->ptr) ? i->ptr->getPSDControl(idx) : 0.0f; }
OrlF32Slice orl_rig_instance_get_psd_control_values(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getPSDControlValues()) : OrlF32Slice{nullptr, 0}; }

uint16_t orl_rig_instance_get_ml_control_count(const OrlRigInstance* i) { return (i && i->ptr) ? i->ptr->getMLControlCount() : 0; }
float orl_rig_instance_get_ml_control(const OrlRigInstance* i, uint16_t idx) { return (i && i->ptr) ? i->ptr->getMLControl(idx) : 0.0f; }
OrlF32Slice orl_rig_instance_get_ml_control_values(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getMLControlValues()) : OrlF32Slice{nullptr, 0}; }
uint16_t orl_rig_instance_get_ml_type_count(const OrlRigInstance* i) { return (i && i->ptr) ? i->ptr->getMLTypeCount() : 0; }
uint16_t orl_rig_instance_get_ml_operation_set_count(const OrlRigInstance* i, uint16_t t) { return (i && i->ptr) ? i->ptr->getMLOperationSetCount(t) : 0; }
uint16_t orl_rig_instance_get_ml_operation_count(const OrlRigInstance* i, uint16_t t, uint16_t s) { return (i && i->ptr) ? i->ptr->getMLOperationCount(t, s) : 0; }
OrlF32Slice orl_rig_instance_get_ml_mask_values(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getMLMaskValues()) : OrlF32Slice{nullptr, 0}; }
void orl_rig_instance_set_ml_mask_values(OrlRigInstance* i, const float* vals, size_t len) {
    if (!i || !i->ptr || !vals) return;
    auto dst = i->ptr->getMLMaskValues();
    const size_t n = std::min(len, dst.size());
    std::memcpy(dst.data(), vals, n * sizeof(float));
}

uint16_t orl_rig_instance_get_rbf_control_count(const OrlRigInstance* i) { return (i && i->ptr) ? i->ptr->getRBFControlCount() : 0; }
float orl_rig_instance_get_rbf_control(const OrlRigInstance* i, uint16_t idx) { return (i && i->ptr) ? i->ptr->getRBFControl(idx) : 0.0f; }
OrlF32Slice orl_rig_instance_get_rbf_control_values(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getRBFControlValues()) : OrlF32Slice{nullptr, 0}; }

OrlF32Slice orl_rig_instance_get_joint_outputs(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getJointOutputs()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_rig_instance_get_blendshape_outputs(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getBlendShapeOutputs()) : OrlF32Slice{nullptr, 0}; }
OrlF32Slice orl_rig_instance_get_animated_map_outputs(const OrlRigInstance* i) { return (i && i->ptr) ? to_f32(i->ptr->getAnimatedMapOutputs()) : OrlF32Slice{nullptr, 0}; }

}  // extern "C"
