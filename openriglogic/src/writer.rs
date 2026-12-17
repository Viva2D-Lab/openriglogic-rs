use std::ffi::CString;
use std::path::Path;
use std::ptr::NonNull;
use std::slice;

use crate::dna::{
    Archetype, CoordinateSystem, DataLayer, DnaReader, Gender, RotationUnit, TranslationUnit,
    UnknownLayerPolicy,
};
use crate::{last_error, Error, Result};

/// Writer for creating or modifying MetaHuman `.dna` files (Binary or JSON, to disk or memory).
pub struct DnaWriter {
    ptr: NonNull<openriglogic_sys::OrlDnaWriter>,
}

unsafe impl Send for DnaWriter {}

fn to_cstring(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

fn vec3_buf(items: &[[f32; 3]]) -> Vec<openriglogic_sys::OrlVec3> {
    items
        .iter()
        .map(|&[x, y, z]| openriglogic_sys::OrlVec3 { x, y, z })
        .collect()
}

impl DnaWriter {
    /// Create a binary `.dna` writer targeting a file on disk.
    pub fn to_binary_file(path: impl AsRef<Path>) -> Result<Self> {
        let s = path
            .as_ref()
            .to_str()
            .ok_or_else(|| Error::InvalidPath("non-UTF-8 path".to_string()))?;
        let c_path =
            CString::new(s).map_err(|_| Error::InvalidPath("interior NUL byte".to_string()))?;
        let ptr = unsafe { openriglogic_sys::orl_dna_writer_create_binary_file(c_path.as_ptr()) };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to create binary DNA file writer"))
    }

    /// Create an in-memory binary `.dna` writer. Call [`Self::finish_bytes`] to retrieve the buffer.
    pub fn to_binary_memory() -> Result<Self> {
        let ptr = unsafe { openriglogic_sys::orl_dna_writer_create_binary_memory() };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to create binary DNA memory writer"))
    }

    /// Create a JSON `.dna` writer targeting a file on disk.
    pub fn to_json_file(path: impl AsRef<Path>, indent_width: u32) -> Result<Self> {
        let s = path
            .as_ref()
            .to_str()
            .ok_or_else(|| Error::InvalidPath("non-UTF-8 path".to_string()))?;
        let c_path =
            CString::new(s).map_err(|_| Error::InvalidPath("interior NUL byte".to_string()))?;
        let ptr = unsafe {
            openriglogic_sys::orl_dna_writer_create_json_file(c_path.as_ptr(), indent_width)
        };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to create JSON DNA file writer"))
    }

    /// Create an in-memory JSON `.dna` writer. Call [`Self::finish_bytes`] or [`Self::finish_string`].
    pub fn to_json_memory(indent_width: u32) -> Result<Self> {
        let ptr = unsafe { openriglogic_sys::orl_dna_writer_create_json_memory(indent_width) };
        NonNull::new(ptr)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| last_error("failed to create JSON DNA memory writer"))
    }

    /// Copy all selected layers from an existing [`DnaReader`].
    pub fn set_from(
        &mut self,
        reader: &DnaReader,
        layer: DataLayer,
        unknown_policy: UnknownLayerPolicy,
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_from(
                self.ptr.as_ptr(),
                reader.as_ptr(),
                layer as u8,
                unknown_policy as u8,
            )
        }
    }

    /// Flush and serialize the DNA stream to disk (for file writers).
    pub fn write(&mut self) -> Result<()> {
        let ok = unsafe { openriglogic_sys::orl_dna_writer_write(self.ptr.as_ptr()) };
        if ok == 1 {
            Ok(())
        } else {
            Err(last_error("failed to write DNA"))
        }
    }

    /// Flush and return the serialized bytes (for in-memory Binary or JSON writers).
    pub fn finish_bytes(&mut self) -> Result<Vec<u8>> {
        let mut buf: *mut u8 = std::ptr::null_mut();
        let mut len: usize = 0;
        let ok = unsafe {
            openriglogic_sys::orl_dna_writer_finish_memory(self.ptr.as_ptr(), &mut buf, &mut len)
        };
        if ok != 1 {
            return Err(last_error("failed to serialize DNA to memory"));
        }
        let out = if buf.is_null() || len == 0 {
            Vec::new()
        } else {
            unsafe { slice::from_raw_parts(buf, len) }.to_vec()
        };
        unsafe { openriglogic_sys::orl_free_bytes(buf) };
        Ok(out)
    }

    /// Flush and return the serialized UTF-8 string (for in-memory JSON writers).
    pub fn finish_string(&mut self) -> Result<String> {
        let bytes = self.finish_bytes()?;
        String::from_utf8(bytes).map_err(|e| Error::OpenRigLogic(format!("invalid UTF-8 JSON: {e}")))
    }

    // --- Header & Descriptor ---

    pub fn set_file_format_generation(&mut self, generation: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_file_format_generation(
                self.ptr.as_ptr(),
                generation,
            )
        }
    }
    pub fn set_file_format_version(&mut self, version: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_file_format_version(self.ptr.as_ptr(), version)
        }
    }
    pub fn set_name(&mut self, name: &str) {
        let c = to_cstring(name);
        unsafe { openriglogic_sys::orl_dna_writer_set_name(self.ptr.as_ptr(), c.as_ptr()) }
    }
    pub fn set_archetype(&mut self, archetype: Archetype) {
        unsafe { openriglogic_sys::orl_dna_writer_set_archetype(self.ptr.as_ptr(), archetype as u8) }
    }
    pub fn set_gender(&mut self, gender: Gender) {
        unsafe { openriglogic_sys::orl_dna_writer_set_gender(self.ptr.as_ptr(), gender as u8) }
    }
    pub fn set_age(&mut self, age: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_set_age(self.ptr.as_ptr(), age) }
    }
    pub fn clear_metadata(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_metadata(self.ptr.as_ptr()) }
    }
    pub fn set_metadata(&mut self, key: &str, value: &str) {
        let ck = to_cstring(key);
        let cv = to_cstring(value);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_metadata(
                self.ptr.as_ptr(),
                ck.as_ptr(),
                cv.as_ptr(),
            )
        }
    }
    pub fn set_translation_unit(&mut self, unit: TranslationUnit) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_translation_unit(self.ptr.as_ptr(), unit as u8)
        }
    }
    pub fn set_rotation_unit(&mut self, unit: RotationUnit) {
        unsafe { openriglogic_sys::orl_dna_writer_set_rotation_unit(self.ptr.as_ptr(), unit as u8) }
    }
    pub fn set_coordinate_system(&mut self, cs: CoordinateSystem) {
        let sys_cs = openriglogic_sys::OrlCoordinateSystem {
            x_axis: cs.x_axis,
            y_axis: cs.y_axis,
            z_axis: cs.z_axis,
        };
        unsafe { openriglogic_sys::orl_dna_writer_set_coordinate_system(self.ptr.as_ptr(), sys_cs) }
    }
    pub fn set_lod_count(&mut self, lod_count: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_set_lod_count(self.ptr.as_ptr(), lod_count) }
    }
    pub fn set_db_max_lod(&mut self, lod: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_set_db_max_lod(self.ptr.as_ptr(), lod) }
    }
    pub fn set_db_complexity(&mut self, complexity: &str) {
        let c = to_cstring(complexity);
        unsafe { openriglogic_sys::orl_dna_writer_set_db_complexity(self.ptr.as_ptr(), c.as_ptr()) }
    }
    pub fn set_db_name(&mut self, name: &str) {
        let c = to_cstring(name);
        unsafe { openriglogic_sys::orl_dna_writer_set_db_name(self.ptr.as_ptr(), c.as_ptr()) }
    }

    // --- Definition ---

    pub fn set_gui_control_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_gui_control_name(
                self.ptr.as_ptr(),
                index,
                c.as_ptr(),
            )
        }
    }
    pub fn set_raw_control_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_raw_control_name(
                self.ptr.as_ptr(),
                index,
                c.as_ptr(),
            )
        }
    }
    pub fn set_joint_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_name(self.ptr.as_ptr(), index, c.as_ptr())
        }
    }
    pub fn set_joint_indices(&mut self, list_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_indices(
                self.ptr.as_ptr(),
                list_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_lod_joint_mapping(&mut self, lod: u16, list_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_lod_joint_mapping(self.ptr.as_ptr(), lod, list_index)
        }
    }
    pub fn set_joint_hierarchy(&mut self, parents: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_hierarchy(
                self.ptr.as_ptr(),
                parents.as_ptr(),
                parents.len() as u16,
            )
        }
    }
    pub fn set_neutral_joint_translations(&mut self, translations: &[[f32; 3]]) {
        let buf = vec3_buf(translations);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neutral_joint_translations(
                self.ptr.as_ptr(),
                buf.as_ptr(),
                buf.len() as u16,
            )
        }
    }
    pub fn set_neutral_joint_rotations(&mut self, rotations: &[[f32; 3]]) {
        let buf = vec3_buf(rotations);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neutral_joint_rotations(
                self.ptr.as_ptr(),
                buf.as_ptr(),
                buf.len() as u16,
            )
        }
    }
    pub fn set_blendshape_channel_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_channel_name(
                self.ptr.as_ptr(),
                index,
                c.as_ptr(),
            )
        }
    }
    pub fn set_blendshape_channel_indices(&mut self, list_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_channel_indices(
                self.ptr.as_ptr(),
                list_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_lod_blendshape_channel_mapping(&mut self, lod: u16, list_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_lod_blendshape_channel_mapping(
                self.ptr.as_ptr(),
                lod,
                list_index,
            )
        }
    }
    pub fn set_animated_map_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_name(
                self.ptr.as_ptr(),
                index,
                c.as_ptr(),
            )
        }
    }
    pub fn set_animated_map_indices(&mut self, list_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_indices(
                self.ptr.as_ptr(),
                list_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_lod_animated_map_mapping(&mut self, lod: u16, list_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_lod_animated_map_mapping(
                self.ptr.as_ptr(),
                lod,
                list_index,
            )
        }
    }
    pub fn set_mesh_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_mesh_name(self.ptr.as_ptr(), index, c.as_ptr())
        }
    }
    pub fn set_mesh_indices(&mut self, list_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_mesh_indices(
                self.ptr.as_ptr(),
                list_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_lod_mesh_mapping(&mut self, lod: u16, list_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_lod_mesh_mapping(self.ptr.as_ptr(), lod, list_index)
        }
    }
    pub fn set_mesh_blendshape_channel_mapping(
        &mut self,
        lod: u16,
        mesh_index: u16,
        channel_index: u16,
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_mesh_blendshape_channel_mapping(
                self.ptr.as_ptr(),
                lod,
                mesh_index,
                channel_index,
            )
        }
    }

    // --- Behavior ---

    pub fn set_gui_to_raw_input_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_gui_to_raw_input_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_gui_to_raw_output_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_gui_to_raw_output_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_gui_to_raw_from_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_gui_to_raw_from_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_gui_to_raw_to_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_gui_to_raw_to_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_gui_to_raw_slope_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_gui_to_raw_slope_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_gui_to_raw_cut_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_gui_to_raw_cut_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_psd_count(&mut self, count: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_set_psd_count(self.ptr.as_ptr(), count) }
    }
    pub fn set_psd_row_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_psd_row_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_psd_column_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_psd_column_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_psd_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_psd_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_joint_row_count(&mut self, count: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_set_joint_row_count(self.ptr.as_ptr(), count) }
    }
    pub fn set_joint_column_count(&mut self, count: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_set_joint_column_count(self.ptr.as_ptr(), count) }
    }
    pub fn set_joint_group_lods(&mut self, group_index: u16, lods: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_group_lods(
                self.ptr.as_ptr(),
                group_index,
                lods.as_ptr(),
                lods.len() as u16,
            )
        }
    }
    pub fn set_joint_group_input_indices(&mut self, group_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_group_input_indices(
                self.ptr.as_ptr(),
                group_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_joint_group_output_indices(&mut self, group_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_group_output_indices(
                self.ptr.as_ptr(),
                group_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_joint_group_values(&mut self, group_index: u16, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_group_values(
                self.ptr.as_ptr(),
                group_index,
                values.as_ptr(),
                values.len() as u32,
            )
        }
    }
    pub fn set_joint_group_joint_indices(&mut self, group_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_group_joint_indices(
                self.ptr.as_ptr(),
                group_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_blendshape_channel_lods(&mut self, lods: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_channel_lods(
                self.ptr.as_ptr(),
                lods.as_ptr(),
                lods.len() as u16,
            )
        }
    }
    pub fn set_blendshape_channel_input_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_channel_input_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_blendshape_channel_output_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_channel_output_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_animated_map_lods(&mut self, lods: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_lods(
                self.ptr.as_ptr(),
                lods.as_ptr(),
                lods.len() as u16,
            )
        }
    }
    pub fn set_animated_map_input_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_input_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_animated_map_output_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_output_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_animated_map_from_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_from_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_animated_map_to_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_to_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_animated_map_slope_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_slope_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_animated_map_cut_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_animated_map_cut_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }

    // --- Geometry ---

    pub fn set_vertex_positions(&mut self, mesh_index: u16, positions: &[[f32; 3]]) {
        let buf = vec3_buf(positions);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_vertex_positions(
                self.ptr.as_ptr(),
                mesh_index,
                buf.as_ptr(),
                buf.len() as u32,
            )
        }
    }
    pub fn set_vertex_uvs(&mut self, mesh_index: u16, uvs: &[[f32; 2]]) {
        let buf: Vec<_> = uvs
            .iter()
            .map(|&[u, v]| openriglogic_sys::OrlTexCoord { u, v })
            .collect();
        unsafe {
            openriglogic_sys::orl_dna_writer_set_vertex_uvs(
                self.ptr.as_ptr(),
                mesh_index,
                buf.as_ptr(),
                buf.len() as u32,
            )
        }
    }
    pub fn set_vertex_normals(&mut self, mesh_index: u16, normals: &[[f32; 3]]) {
        let buf = vec3_buf(normals);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_vertex_normals(
                self.ptr.as_ptr(),
                mesh_index,
                buf.as_ptr(),
                buf.len() as u32,
            )
        }
    }
    pub fn set_vertex_layouts(&mut self, mesh_index: u16, layouts: &[(u32, u32, u32)]) {
        let buf: Vec<_> = layouts
            .iter()
            .map(|&(position, texture_coordinate, normal)| openriglogic_sys::OrlVertexLayout {
                position,
                texture_coordinate,
                normal,
            })
            .collect();
        unsafe {
            openriglogic_sys::orl_dna_writer_set_vertex_layouts(
                self.ptr.as_ptr(),
                mesh_index,
                buf.as_ptr(),
                buf.len() as u32,
            )
        }
    }
    pub fn set_face_vertex_layout_indices(
        &mut self,
        mesh_index: u16,
        face_index: u32,
        layout_indices: &[u32],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_face_vertex_layout_indices(
                self.ptr.as_ptr(),
                mesh_index,
                face_index,
                layout_indices.as_ptr(),
                layout_indices.len() as u32,
            )
        }
    }
    pub fn set_max_influence_per_vertex(&mut self, mesh_index: u16, max_inf: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_max_influence_per_vertex(
                self.ptr.as_ptr(),
                mesh_index,
                max_inf,
            )
        }
    }
    pub fn set_skin_weights_values(&mut self, mesh_index: u16, vertex_index: u32, weights: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_skin_weights_values(
                self.ptr.as_ptr(),
                mesh_index,
                vertex_index,
                weights.as_ptr(),
                weights.len() as u16,
            )
        }
    }
    pub fn set_skin_weights_joint_indices(
        &mut self,
        mesh_index: u16,
        vertex_index: u32,
        joints: &[u16],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_skin_weights_joint_indices(
                self.ptr.as_ptr(),
                mesh_index,
                vertex_index,
                joints.as_ptr(),
                joints.len() as u16,
            )
        }
    }
    pub fn set_blendshape_channel_index(
        &mut self,
        mesh_index: u16,
        target_index: u16,
        channel_index: u16,
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_channel_index(
                self.ptr.as_ptr(),
                mesh_index,
                target_index,
                channel_index,
            )
        }
    }
    pub fn set_blendshape_target_deltas(
        &mut self,
        mesh_index: u16,
        target_index: u16,
        deltas: &[[f32; 3]],
    ) {
        let buf = vec3_buf(deltas);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_target_deltas(
                self.ptr.as_ptr(),
                mesh_index,
                target_index,
                buf.as_ptr(),
                buf.len() as u32,
            )
        }
    }
    pub fn set_blendshape_target_vertex_indices(
        &mut self,
        mesh_index: u16,
        target_index: u16,
        vertex_indices: &[u32],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_blendshape_target_vertex_indices(
                self.ptr.as_ptr(),
                mesh_index,
                target_index,
                vertex_indices.as_ptr(),
                vertex_indices.len() as u32,
            )
        }
    }

    // --- JointBehaviorMetadata ---

    pub fn clear_joint_representations(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_joint_representations(self.ptr.as_ptr()) }
    }
    pub fn set_joint_translation_representation(&mut self, joint_index: u16, repr: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_translation_representation(
                self.ptr.as_ptr(),
                joint_index,
                repr,
            )
        }
    }
    pub fn set_joint_rotation_representation(&mut self, joint_index: u16, repr: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_rotation_representation(
                self.ptr.as_ptr(),
                joint_index,
                repr,
            )
        }
    }
    pub fn set_joint_scale_representation(&mut self, joint_index: u16, repr: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_joint_scale_representation(
                self.ptr.as_ptr(),
                joint_index,
                repr,
            )
        }
    }

    // --- TwistSwingBehavior ---

    pub fn clear_twists(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_twists(self.ptr.as_ptr()) }
    }
    pub fn delete_twist(&mut self, twist_index: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_delete_twist(self.ptr.as_ptr(), twist_index) }
    }
    pub fn set_twist_setup_axis(&mut self, twist_index: u16, axis: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_twist_setup_axis(
                self.ptr.as_ptr(),
                twist_index,
                axis,
            )
        }
    }
    pub fn set_twist_input_control_indices(&mut self, twist_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_twist_input_control_indices(
                self.ptr.as_ptr(),
                twist_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_twist_output_joint_indices(&mut self, twist_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_twist_output_joint_indices(
                self.ptr.as_ptr(),
                twist_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_twist_blend_weights(&mut self, twist_index: u16, weights: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_twist_blend_weights(
                self.ptr.as_ptr(),
                twist_index,
                weights.as_ptr(),
                weights.len() as u16,
            )
        }
    }
    pub fn clear_swings(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_swings(self.ptr.as_ptr()) }
    }
    pub fn delete_swing(&mut self, swing_index: u16) {
        unsafe { openriglogic_sys::orl_dna_writer_delete_swing(self.ptr.as_ptr(), swing_index) }
    }
    pub fn set_swing_setup_axis(&mut self, swing_index: u16, axis: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_swing_setup_axis(
                self.ptr.as_ptr(),
                swing_index,
                axis,
            )
        }
    }
    pub fn set_swing_input_control_indices(&mut self, swing_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_swing_input_control_indices(
                self.ptr.as_ptr(),
                swing_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_swing_output_joint_indices(&mut self, swing_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_swing_output_joint_indices(
                self.ptr.as_ptr(),
                swing_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_swing_blend_weights(&mut self, swing_index: u16, weights: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_swing_blend_weights(
                self.ptr.as_ptr(),
                swing_index,
                weights.as_ptr(),
                weights.len() as u16,
            )
        }
    }

    // --- RBFBehavior ---

    pub fn clear_rbf_poses(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_rbf_poses(self.ptr.as_ptr()) }
    }
    pub fn set_rbf_pose_name(&mut self, pose_index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_pose_name(
                self.ptr.as_ptr(),
                pose_index,
                c.as_ptr(),
            )
        }
    }
    pub fn set_rbf_pose_scale(&mut self, pose_index: u16, scale: f32) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_pose_scale(self.ptr.as_ptr(), pose_index, scale)
        }
    }
    pub fn clear_rbf_pose_control_names(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_rbf_pose_control_names(self.ptr.as_ptr()) }
    }
    pub fn set_rbf_pose_control_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_pose_control_name(
                self.ptr.as_ptr(),
                index,
                c.as_ptr(),
            )
        }
    }
    pub fn set_rbf_pose_input_control_indices(&mut self, pose_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_pose_input_control_indices(
                self.ptr.as_ptr(),
                pose_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_rbf_pose_output_control_indices(&mut self, pose_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_pose_output_control_indices(
                self.ptr.as_ptr(),
                pose_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_rbf_pose_output_control_weights(&mut self, pose_index: u16, weights: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_pose_output_control_weights(
                self.ptr.as_ptr(),
                pose_index,
                weights.as_ptr(),
                weights.len() as u16,
            )
        }
    }
    pub fn clear_rbf_solvers(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_rbf_solvers(self.ptr.as_ptr()) }
    }
    pub fn clear_rbf_solver_indices(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_rbf_solver_indices(self.ptr.as_ptr()) }
    }
    pub fn set_rbf_solver_indices(&mut self, list_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_indices(
                self.ptr.as_ptr(),
                list_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn clear_lod_rbf_solver_mappings(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_lod_rbf_solver_mappings(self.ptr.as_ptr()) }
    }
    pub fn set_lod_rbf_solver_mapping(&mut self, lod: u16, list_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_lod_rbf_solver_mapping(
                self.ptr.as_ptr(),
                lod,
                list_index,
            )
        }
    }
    pub fn set_rbf_solver_name(&mut self, solver_index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_name(
                self.ptr.as_ptr(),
                solver_index,
                c.as_ptr(),
            )
        }
    }
    pub fn set_rbf_solver_raw_control_indices(&mut self, solver_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_raw_control_indices(
                self.ptr.as_ptr(),
                solver_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_rbf_solver_pose_indices(&mut self, solver_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_pose_indices(
                self.ptr.as_ptr(),
                solver_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_rbf_solver_raw_control_values(&mut self, solver_index: u16, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_raw_control_values(
                self.ptr.as_ptr(),
                solver_index,
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
    pub fn set_rbf_solver_type(&mut self, solver_index: u16, solver_type: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_type(
                self.ptr.as_ptr(),
                solver_index,
                solver_type,
            )
        }
    }
    pub fn set_rbf_solver_radius(&mut self, solver_index: u16, radius: f32) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_radius(
                self.ptr.as_ptr(),
                solver_index,
                radius,
            )
        }
    }
    pub fn set_rbf_solver_automatic_radius(&mut self, solver_index: u16, auto_radius: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_automatic_radius(
                self.ptr.as_ptr(),
                solver_index,
                auto_radius,
            )
        }
    }
    pub fn set_rbf_solver_weight_threshold(&mut self, solver_index: u16, threshold: f32) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_weight_threshold(
                self.ptr.as_ptr(),
                solver_index,
                threshold,
            )
        }
    }
    pub fn set_rbf_solver_distance_method(&mut self, solver_index: u16, method: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_distance_method(
                self.ptr.as_ptr(),
                solver_index,
                method,
            )
        }
    }
    pub fn set_rbf_solver_normalize_method(&mut self, solver_index: u16, method: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_normalize_method(
                self.ptr.as_ptr(),
                solver_index,
                method,
            )
        }
    }
    pub fn set_rbf_solver_function_type(&mut self, solver_index: u16, fn_type: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_function_type(
                self.ptr.as_ptr(),
                solver_index,
                fn_type,
            )
        }
    }
    pub fn set_rbf_solver_twist_axis(&mut self, solver_index: u16, axis: u8) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_rbf_solver_twist_axis(
                self.ptr.as_ptr(),
                solver_index,
                axis,
            )
        }
    }

    // --- MachineLearnedBehavior ---

    pub fn clear_ml_control_names(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_ml_control_names(self.ptr.as_ptr()) }
    }
    pub fn set_ml_control_name(&mut self, index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_control_name(
                self.ptr.as_ptr(),
                index,
                c.as_ptr(),
            )
        }
    }
    pub fn clear_neural_networks(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_neural_networks(self.ptr.as_ptr()) }
    }
    pub fn clear_neural_network_indices(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_neural_network_indices(self.ptr.as_ptr()) }
    }
    pub fn set_neural_network_indices(&mut self, list_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_indices(
                self.ptr.as_ptr(),
                list_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn clear_lod_neural_network_mappings(&mut self) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_lod_neural_network_mappings(self.ptr.as_ptr())
        }
    }
    pub fn set_lod_neural_network_mapping(&mut self, lod: u16, list_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_lod_neural_network_mapping(
                self.ptr.as_ptr(),
                lod,
                list_index,
            )
        }
    }
    pub fn clear_mesh_region_names(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_mesh_region_names(self.ptr.as_ptr()) }
    }
    pub fn clear_mesh_region_names_for_mesh(&mut self, mesh_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_mesh_region_names_for_mesh(
                self.ptr.as_ptr(),
                mesh_index,
            )
        }
    }
    pub fn set_mesh_region_name(&mut self, mesh_index: u16, region_index: u16, name: &str) {
        let c = to_cstring(name);
        unsafe {
            openriglogic_sys::orl_dna_writer_set_mesh_region_name(
                self.ptr.as_ptr(),
                mesh_index,
                region_index,
                c.as_ptr(),
            )
        }
    }
    pub fn clear_neural_network_indices_per_mesh_region(&mut self) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_neural_network_indices_per_mesh_region(
                self.ptr.as_ptr(),
            )
        }
    }
    pub fn set_neural_network_indices_for_mesh_region(
        &mut self,
        mesh_index: u16,
        region_index: u16,
        indices: &[u16],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_indices_for_mesh_region(
                self.ptr.as_ptr(),
                mesh_index,
                region_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn delete_neural_network(&mut self, net_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_delete_neural_network(self.ptr.as_ptr(), net_index)
        }
    }
    pub fn set_neural_network_input_indices(&mut self, net_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_input_indices(
                self.ptr.as_ptr(),
                net_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_neural_network_output_indices(&mut self, net_index: u16, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_output_indices(
                self.ptr.as_ptr(),
                net_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn clear_neural_network_layers(&mut self, net_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_neural_network_layers(
                self.ptr.as_ptr(),
                net_index,
            )
        }
    }
    pub fn set_neural_network_layer_activation_function(
        &mut self,
        net_index: u16,
        layer_index: u16,
        fn_type: u8,
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_layer_activation_function(
                self.ptr.as_ptr(),
                net_index,
                layer_index,
                fn_type,
            )
        }
    }
    pub fn set_neural_network_layer_activation_params(
        &mut self,
        net_index: u16,
        layer_index: u16,
        params: &[f32],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_layer_activation_params(
                self.ptr.as_ptr(),
                net_index,
                layer_index,
                params.as_ptr(),
                params.len() as u16,
            )
        }
    }
    pub fn set_neural_network_layer_biases(
        &mut self,
        net_index: u16,
        layer_index: u16,
        biases: &[f32],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_layer_biases(
                self.ptr.as_ptr(),
                net_index,
                layer_index,
                biases.as_ptr(),
                biases.len() as u32,
            )
        }
    }
    pub fn set_neural_network_layer_weights(
        &mut self,
        net_index: u16,
        layer_index: u16,
        weights: &[f32],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_neural_network_layer_weights(
                self.ptr.as_ptr(),
                net_index,
                layer_index,
                weights.as_ptr(),
                weights.len() as u32,
            )
        }
    }

    // --- MachineLearnedBehaviorExt ---

    pub fn clear_ml_ext_data(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_clear_ml_ext_data(self.ptr.as_ptr()) }
    }
    pub fn clear_ml_operation_sets(&mut self, ml_type_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_ml_operation_sets(
                self.ptr.as_ptr(),
                ml_type_index,
            )
        }
    }
    pub fn clear_ml_operations(&mut self, ml_type_index: u16, ml_op_set_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_ml_operations(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
            )
        }
    }
    pub fn set_ml_operation_type(
        &mut self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        op_type: u8,
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_operation_type(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
                op_type,
            )
        }
    }
    pub fn set_ml_operation_parameters(
        &mut self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        params: &[u32],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_operation_parameters(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
                params.as_ptr(),
                params.len() as u16,
            )
        }
    }
    pub fn set_ml_operation_dep_op_set_indices(
        &mut self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        indices: &[u16],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_operation_dep_op_set_indices(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_ml_operation_dep_op_indices(
        &mut self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        ml_op_index: u16,
        indices: &[u16],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_operation_dep_op_indices(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                ml_op_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn clear_ml_operation_indices_and_lod_mappings(&mut self) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_ml_operation_indices_and_lod_mappings(
                self.ptr.as_ptr(),
            )
        }
    }
    pub fn clear_ml_operation_indices(&mut self, ml_type_index: u16, ml_op_set_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_ml_operation_indices(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
            )
        }
    }
    pub fn clear_lod_ml_operation_mappings(&mut self, ml_type_index: u16, ml_op_set_index: u16) {
        unsafe {
            openriglogic_sys::orl_dna_writer_clear_lod_ml_operation_mappings(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
            )
        }
    }
    pub fn set_ml_operation_indices(
        &mut self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        list_index: u16,
        indices: &[u16],
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_operation_indices(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                list_index,
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_lod_ml_operation_mapping(
        &mut self,
        ml_type_index: u16,
        ml_op_set_index: u16,
        lod: u16,
        list_index: u16,
    ) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_lod_ml_operation_mapping(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
                lod,
                list_index,
            )
        }
    }
    pub fn set_ml_joints_input_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_joints_input_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_ml_joints_output_indices(&mut self, indices: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_joints_output_indices(
                self.ptr.as_ptr(),
                indices.as_ptr(),
                indices.len() as u16,
            )
        }
    }
    pub fn set_ml_joints_parameter_keys(&mut self, keys: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_joints_parameter_keys(
                self.ptr.as_ptr(),
                keys.as_ptr(),
                keys.len() as u16,
            )
        }
    }
    pub fn set_ml_joints_parameter_values(&mut self, values: &[u16]) {
        unsafe {
            openriglogic_sys::orl_dna_writer_set_ml_joints_parameter_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len() as u16,
            )
        }
    }
}

impl Drop for DnaWriter {
    fn drop(&mut self) {
        unsafe { openriglogic_sys::orl_dna_writer_destroy(self.ptr.as_ptr()) }
    }
}
