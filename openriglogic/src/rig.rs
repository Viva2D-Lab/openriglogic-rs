use std::ptr::NonNull;
use std::slice;
use std::sync::Arc;

use crate::{f32_slice, last_error, u16_slice, Configuration, DnaReader, Result, Stats};

struct RigLogicInner {
    ptr: NonNull<openriglogic_sys::OrlRigLogic>,
}

// Epic Games' RigLogic is explicitly stateless and thread-safe across all evaluation methods.
unsafe impl Send for RigLogicInner {}
unsafe impl Sync for RigLogicInner {}

impl Drop for RigLogicInner {
    fn drop(&mut self) {
        unsafe { openriglogic_sys::orl_rig_logic_destroy(self.ptr.as_ptr()) }
    }
}

/// Stateless, thread-safe RigLogic evaluation engine.
///
/// Cloning `RigLogic` is cheap (reference-counted) and multiple [`RigInstance`]s
/// can be evaluated concurrently on separate threads.
#[derive(Clone)]
pub struct RigLogic {
    inner: Arc<RigLogicInner>,
}

impl RigLogic {
    /// Build an optimized RigLogic evaluator from a loaded [`DnaReader`].
    pub fn new(reader: &DnaReader, config: &Configuration) -> Result<Self> {
        let sys_cfg = config.to_sys();
        let ptr = unsafe { openriglogic_sys::orl_rig_logic_create(reader.as_ptr(), &sys_cfg) };
        let inner = NonNull::new(ptr)
            .map(|ptr| Arc::new(RigLogicInner { ptr }))
            .ok_or_else(|| last_error("failed to create RigLogic"))?;
        Ok(Self { inner })
    }

    /// Restore an initialized `RigLogic` engine directly from a snapshot created by [`Self::dump`].
    ///
    /// Snapshots are tied to the exact OpenRigLogic library version that created them.
    pub fn restore(snapshot: &[u8]) -> Result<Self> {
        let ptr = unsafe { openriglogic_sys::orl_rig_logic_restore(snapshot.as_ptr(), snapshot.len()) };
        let inner = NonNull::new(ptr)
            .map(|ptr| Arc::new(RigLogicInner { ptr }))
            .ok_or_else(|| last_error("failed to restore RigLogic snapshot"))?;
        Ok(Self { inner })
    }

    /// Serialize this initialized `RigLogic` engine to a binary snapshot for fast cold-start loading.
    pub fn dump(&self) -> Result<Vec<u8>> {
        let mut buf: *mut u8 = std::ptr::null_mut();
        let mut len: usize = 0;
        let ok = unsafe {
            openriglogic_sys::orl_rig_logic_dump(self.inner.ptr.as_ptr(), &mut buf, &mut len)
        };
        if ok != 1 {
            return Err(last_error("failed to dump RigLogic snapshot"));
        }
        let out = if buf.is_null() || len == 0 {
            Vec::new()
        } else {
            unsafe { slice::from_raw_parts(buf, len) }.to_vec()
        };
        unsafe { openriglogic_sys::orl_free_bytes(buf) };
        Ok(out)
    }

    pub fn configuration(&self) -> Configuration {
        let cfg = unsafe { openriglogic_sys::orl_rig_logic_get_configuration(self.inner.ptr.as_ptr()) };
        Configuration::from_sys(&cfg)
    }

    pub fn lod_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_logic_get_lod_count(self.inner.ptr.as_ptr()) }
    }

    pub fn rbf_solver_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_rig_logic_get_rbf_solver_indices_for_lod(
                self.inner.ptr.as_ptr(),
                lod,
            ))
        }
    }

    pub fn ml_operation_indices_for_lod(
        &self,
        lod: u16,
        ml_type_index: u16,
        ml_op_set_index: u16,
    ) -> &[u16] {
        unsafe {
            u16_slice(
                openriglogic_sys::orl_rig_logic_get_ml_operation_indices_for_lod(
                    self.inner.ptr.as_ptr(),
                    lod,
                    ml_type_index,
                    ml_op_set_index,
                ),
            )
        }
    }

    pub fn blendshape_channel_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(
                openriglogic_sys::orl_rig_logic_get_blendshape_channel_indices_for_lod(
                    self.inner.ptr.as_ptr(),
                    lod,
                ),
            )
        }
    }

    pub fn animated_map_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_rig_logic_get_animated_map_indices_for_lod(
                self.inner.ptr.as_ptr(),
                lod,
            ))
        }
    }

    pub fn joint_indices_for_lod(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(openriglogic_sys::orl_rig_logic_get_joint_indices_for_lod(
                self.inner.ptr.as_ptr(),
                lod,
            ))
        }
    }

    pub fn neutral_joint_values(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_logic_get_neutral_joint_values(
                self.inner.ptr.as_ptr(),
            ))
        }
    }

    pub fn joint_variable_attribute_indices(&self, lod: u16) -> &[u16] {
        unsafe {
            u16_slice(
                openriglogic_sys::orl_rig_logic_get_joint_variable_attribute_indices(
                    self.inner.ptr.as_ptr(),
                    lod,
                ),
            )
        }
    }

    pub fn joint_group_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_logic_get_joint_group_count(self.inner.ptr.as_ptr()) }
    }

    pub fn rbf_solver_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_logic_get_rbf_solver_count(self.inner.ptr.as_ptr()) }
    }

    pub fn twist_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_logic_get_twist_count(self.inner.ptr.as_ptr()) }
    }

    pub fn swing_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_logic_get_swing_count(self.inner.ptr.as_ptr()) }
    }

    pub fn mesh_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_logic_get_mesh_count(self.inner.ptr.as_ptr()) }
    }

    pub fn mesh_region_count(&self, mesh_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_rig_logic_get_mesh_region_count(
                self.inner.ptr.as_ptr(),
                mesh_index,
            )
        }
    }

    pub fn ml_type_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_logic_get_ml_type_count(self.inner.ptr.as_ptr()) }
    }

    pub fn ml_operation_set_count(&self, ml_type_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_rig_logic_get_ml_operation_set_count(
                self.inner.ptr.as_ptr(),
                ml_type_index,
            )
        }
    }

    pub fn ml_operation_count(&self, ml_type_index: u16, ml_op_set_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_rig_logic_get_ml_operation_count(
                self.inner.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
            )
        }
    }

    /// Allocate a new per-character [`RigInstance`] backed by this [`RigLogic`].
    pub fn create_instance(&self) -> Result<RigInstance> {
        let ptr = unsafe { openriglogic_sys::orl_rig_instance_create(self.inner.ptr.as_ptr()) };
        let ptr = NonNull::new(ptr).ok_or_else(|| last_error("failed to create RigInstance"))?;
        Ok(RigInstance {
            rig: Arc::clone(&self.inner),
            ptr,
        })
    }
}

/// Per-character stateful input/output buffer evaluated by its parent [`RigLogic`].
pub struct RigInstance {
    rig: Arc<RigLogicInner>,
    ptr: NonNull<openriglogic_sys::OrlRigInstance>,
}

unsafe impl Send for RigInstance {}

impl RigInstance {
    pub fn lod(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_instance_get_lod(self.ptr.as_ptr()) }
    }

    pub fn set_lod(&mut self, lod: u16) {
        unsafe { openriglogic_sys::orl_rig_instance_set_lod(self.ptr.as_ptr(), lod) }
    }

    // --- GUI Controls ---

    pub fn gui_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_instance_get_gui_control_count(self.ptr.as_ptr()) }
    }

    pub fn gui_control(&self, index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_rig_instance_get_gui_control(self.ptr.as_ptr(), index) }
    }

    pub fn set_gui_control(&mut self, index: u16, value: f32) {
        unsafe { openriglogic_sys::orl_rig_instance_set_gui_control(self.ptr.as_ptr(), index, value) }
    }

    pub fn gui_control_values(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_gui_control_values(
                self.ptr.as_ptr(),
            ))
        }
    }

    pub fn set_gui_control_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_rig_instance_set_gui_control_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len(),
            )
        }
    }

    // --- Raw Controls ---

    pub fn raw_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_instance_get_raw_control_count(self.ptr.as_ptr()) }
    }

    pub fn raw_control(&self, index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_rig_instance_get_raw_control(self.ptr.as_ptr(), index) }
    }

    pub fn set_raw_control(&mut self, index: u16, value: f32) {
        unsafe { openriglogic_sys::orl_rig_instance_set_raw_control(self.ptr.as_ptr(), index, value) }
    }

    pub fn raw_control_values(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_raw_control_values(
                self.ptr.as_ptr(),
            ))
        }
    }

    pub fn set_raw_control_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_rig_instance_set_raw_control_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len(),
            )
        }
    }

    /// Zero all raw control inputs.
    pub fn reset_raw_controls(&mut self) {
        for i in 0..self.raw_control_count() {
            self.set_raw_control(i, 0.0);
        }
    }

    // --- PSD / ML / RBF Intermediate Controls ---

    pub fn psd_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_instance_get_psd_control_count(self.ptr.as_ptr()) }
    }

    pub fn psd_control(&self, index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_rig_instance_get_psd_control(self.ptr.as_ptr(), index) }
    }

    pub fn psd_control_values(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_psd_control_values(
                self.ptr.as_ptr(),
            ))
        }
    }

    pub fn ml_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_instance_get_ml_control_count(self.ptr.as_ptr()) }
    }

    pub fn ml_control(&self, index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_rig_instance_get_ml_control(self.ptr.as_ptr(), index) }
    }

    pub fn ml_control_values(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_ml_control_values(
                self.ptr.as_ptr(),
            ))
        }
    }

    pub fn ml_type_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_instance_get_ml_type_count(self.ptr.as_ptr()) }
    }

    pub fn ml_operation_set_count(&self, ml_type_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_rig_instance_get_ml_operation_set_count(
                self.ptr.as_ptr(),
                ml_type_index,
            )
        }
    }

    pub fn ml_operation_count(&self, ml_type_index: u16, ml_op_set_index: u16) -> u16 {
        unsafe {
            openriglogic_sys::orl_rig_instance_get_ml_operation_count(
                self.ptr.as_ptr(),
                ml_type_index,
                ml_op_set_index,
            )
        }
    }

    pub fn ml_mask_values(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_ml_mask_values(
                self.ptr.as_ptr(),
            ))
        }
    }

    pub fn set_ml_mask_values(&mut self, values: &[f32]) {
        unsafe {
            openriglogic_sys::orl_rig_instance_set_ml_mask_values(
                self.ptr.as_ptr(),
                values.as_ptr(),
                values.len(),
            )
        }
    }

    pub fn rbf_control_count(&self) -> u16 {
        unsafe { openriglogic_sys::orl_rig_instance_get_rbf_control_count(self.ptr.as_ptr()) }
    }

    pub fn rbf_control(&self, index: u16) -> f32 {
        unsafe { openriglogic_sys::orl_rig_instance_get_rbf_control(self.ptr.as_ptr(), index) }
    }

    pub fn rbf_control_values(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_rbf_control_values(
                self.ptr.as_ptr(),
            ))
        }
    }

    // --- Evaluation ---

    pub fn map_gui_to_raw(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_map_gui_to_raw(self.rig.ptr.as_ptr(), self.ptr.as_ptr())
        }
    }

    pub fn map_raw_to_gui(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_map_raw_to_gui(self.rig.ptr.as_ptr(), self.ptr.as_ptr())
        }
    }

    pub fn calculate_ml_controls(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_ml_controls(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
            )
        }
    }

    pub fn calculate_ml_controls_indexed(
        &mut self,
        ml_type: u16,
        ml_op_set: u16,
        ml_op: u16,
    ) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_ml_controls_indexed(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
                ml_type,
                ml_op_set,
                ml_op,
            )
        }
    }

    pub fn calculate_rbf_controls(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_rbf_controls(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
            )
        }
    }

    pub fn calculate_rbf_controls_indexed(&mut self, solver_index: u16) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_rbf_controls_indexed(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
                solver_index,
            )
        }
    }

    pub fn calculate_psd_controls(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_psd_controls(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
            )
        }
    }

    pub fn calculate_joints(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_joints(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
            )
        }
    }

    pub fn calculate_joints_group(&mut self, joint_group_index: u16) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_joints_group(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
                joint_group_index,
            )
        }
    }

    pub fn calculate_blendshapes(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_blendshapes(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
            )
        }
    }

    pub fn calculate_animated_maps(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate_animated_maps(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
            )
        }
    }

    /// Run full RigLogic evaluation (PSDs/RBF/ML -> joints, blendshapes, animated maps).
    pub fn calculate(&mut self) {
        unsafe {
            openriglogic_sys::orl_rig_logic_calculate(self.rig.ptr.as_ptr(), self.ptr.as_ptr())
        }
    }

    /// Collect calculation statistics for this instance's current LOD.
    pub fn collect_calculation_stats(&self) -> Stats {
        let st = unsafe {
            openriglogic_sys::orl_rig_logic_collect_calculation_stats(
                self.rig.ptr.as_ptr(),
                self.ptr.as_ptr(),
            )
        };
        Stats::from_sys(&st)
    }

    // --- Outputs ---

    pub fn joint_outputs(&self) -> &[f32] {
        unsafe { f32_slice(openriglogic_sys::orl_rig_instance_get_joint_outputs(self.ptr.as_ptr())) }
    }

    pub fn blendshape_outputs(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_blendshape_outputs(
                self.ptr.as_ptr(),
            ))
        }
    }

    pub fn animated_map_outputs(&self) -> &[f32] {
        unsafe {
            f32_slice(openriglogic_sys::orl_rig_instance_get_animated_map_outputs(
                self.ptr.as_ptr(),
            ))
        }
    }
}

impl Drop for RigInstance {
    fn drop(&mut self) {
        unsafe { openriglogic_sys::orl_rig_instance_destroy(self.ptr.as_ptr()) }
    }
}
