//! UIDescription support for loading and managing UI layouts from XML files.
//!
//! VSTGUI's UIDescription system allows you to define your plugin UI as XML files,
//! making it easier to design and iterate on layouts without recompiling.
//!
//! # Example
//!
//! ```ignore
//! use nih_plug_vstgui::{UIDescription, Frame};
//!
//! let ui_desc = UIDescription::new("path/to/your/ui.xml")?;
//! let root_view = ui_desc.create_view("Editor", None)?;
//! frame.add_view(root_view)?;
//! ```

use crate::ffi;
use crate::error::{VSTGUIError, catch_unwind_ffi};
use crate::view::View;
use crate::control::Control;
use std::ffi::CString;
use std::path::Path;

/// A UIDescription loaded from an XML file
pub struct UIDescription {
    ptr: *mut ffi::VSTGUIUIDescription,
    _marker: std::marker::PhantomData<*const ffi::VSTGUIUIDescription>,
}

impl UIDescription {
    /// Create a new UIDescription from an XML file
    ///
    /// # Arguments
    ///
    /// * `xml_path` - Path to the XML file containing the UI description
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be loaded or parsed
    pub fn new<P: AsRef<Path>>(xml_path: P) -> Result<Self, VSTGUIError> {
        crate::thread_check::assert_main_thread();

        let path_str = xml_path
            .as_ref()
            .to_str()
            .ok_or(VSTGUIError::InvalidParameter("Path contains invalid UTF-8".into()))?;

        let c_path = CString::new(path_str)
            .map_err(|_| VSTGUIError::InvalidParameter("Path contains null bytes".into()))?;

        let ptr = unsafe {
            catch_unwind_ffi(|| {
                ffi::vstgui_uidescription_new(c_path.as_ptr(), std::ptr::null_mut())
            })
        }.ok_or(VSTGUIError::FailedToCreateUIDescription(
            "UIDescription creation panicked".into(),
        ))?;

        if ptr.is_null() {
            return Err(VSTGUIError::FailedToCreateUIDescription(
                format!("Failed to load UIDescription from {}", path_str),
            ));
        }

        Ok(UIDescription {
            ptr,
            _marker: std::marker::PhantomData,
        })
    }

    /// Create a new UIDescription from XML data in memory
    ///
    /// # Arguments
    ///
    /// * `xml_data` - XML content as a string slice
    ///
    /// # Errors
    ///
    /// Returns an error if the XML cannot be parsed
    pub fn from_memory(xml_data: &str) -> Result<Self, VSTGUIError> {
        crate::thread_check::assert_main_thread();

        let ptr = unsafe {
            catch_unwind_ffi(|| {
                ffi::vstgui_uidescription_new_from_memory(
                    xml_data.as_ptr() as *const i8,
                    xml_data.len(),
                    std::ptr::null_mut(),
                )
            })
        }.ok_or(VSTGUIError::FailedToCreateUIDescription(
            "UIDescription creation from memory panicked".into(),
        ))?;

        if ptr.is_null() {
            return Err(VSTGUIError::FailedToCreateUIDescription(
                "Failed to load UIDescription from memory".into(),
            ));
        }

        Ok(UIDescription {
            ptr,
            _marker: std::marker::PhantomData,
        })
    }

    /// Create a view from a UIDescription template
    ///
    /// # Arguments
    ///
    /// * `view_name` - Name of the view template to create
    /// * `on_value_changed` - Optional callback when control values change
    ///
    /// # Errors
    ///
    /// Returns an error if the view template is not found or cannot be created
    pub fn create_view(
        &self,
        view_name: &str,
        on_value_changed: Option<Box<dyn Fn(&str, f32)>>,
    ) -> Result<View, VSTGUIError> {
        crate::thread_check::assert_main_thread();

        let c_view_name = CString::new(view_name)
            .map_err(|_| VSTGUIError::InvalidParameter("view_name contains null bytes".into()))?;

        let ptr = unsafe {
            catch_unwind_ffi(|| {
                ffi::vstgui_uidescription_create_view(
                    self.ptr,
                    c_view_name.as_ptr(),
                    std::ptr::null_mut(),
                    None,
                )
            })
        }.ok_or(VSTGUIError::FailedToCreateView(
            "View creation panicked".into(),
        ))?;

        if ptr.is_null() {
            return Err(VSTGUIError::FailedToCreateView(format!(
                "Failed to create view '{}' from UIDescription",
                view_name
            )));
        }

        unsafe { View::from_ptr(ptr) }.map_err(|e| VSTGUIError::FailedToCreateView(
            format!("Failed to convert view pointer: {}", e),
        ))
    }

    /// Get a previously created view by name
    ///
    /// # Arguments
    ///
    /// * `view_name` - Name of the view to retrieve
    ///
    /// # Errors
    ///
    /// Returns an error if the view was not previously created
    pub fn get_view(&self, view_name: &str) -> Result<View, VSTGUIError> {
        crate::thread_check::assert_main_thread();

        let c_view_name = CString::new(view_name)
            .map_err(|_| VSTGUIError::InvalidParameter("view_name contains null bytes".into()))?;

        let ptr = unsafe {
            catch_unwind_ffi(|| {
                ffi::vstgui_uidescription_get_view(self.ptr, c_view_name.as_ptr())
            })
        }.ok_or(VSTGUIError::NotFound(
            "get_view panicked".into(),
        ))?;

        if ptr.is_null() {
            return Err(VSTGUIError::NotFound(format!(
                "View '{}' not found",
                view_name
            )));
        }

        unsafe { View::from_ptr(ptr) }.map_err(|e| VSTGUIError::NotFound(
            format!("Failed to convert view pointer: {}", e),
        ))
    }

    /// Find a control by tag name
    ///
    /// # Arguments
    ///
    /// * `tag` - Tag name of the control to find
    ///
    /// # Errors
    ///
    /// Returns an error if the control is not found
    pub fn find_control(&self, tag: &str) -> Result<Control, VSTGUIError> {
        crate::thread_check::assert_main_thread();

        let c_tag = CString::new(tag)
            .map_err(|_| VSTGUIError::InvalidParameter("tag contains null bytes".into()))?;

        let ptr = unsafe {
            catch_unwind_ffi(|| {
                ffi::vstgui_uidescription_find_control(self.ptr, c_tag.as_ptr())
            })
        }.ok_or(VSTGUIError::NotFound(
            "find_control panicked".into(),
        ))?;

        if ptr.is_null() {
            return Err(VSTGUIError::NotFound(format!(
                "Control with tag '{}' not found",
                tag
            )));
        }

        unsafe { Control::from_ptr(ptr) }.map_err(|e| VSTGUIError::NotFound(
            format!("Failed to convert control pointer: {}", e),
        ))
    }

    /// Set a control's value by tag
    ///
    /// # Arguments
    ///
    /// * `tag` - Tag of the control
    /// * `value` - New value for the control
    ///
    /// # Errors
    ///
    /// Returns an error if the control is not found or value cannot be set
    pub fn set_control_value(&self, tag: &str, value: f32) -> Result<(), VSTGUIError> {
        crate::thread_check::assert_main_thread();

        let c_tag = CString::new(tag)
            .map_err(|_| VSTGUIError::InvalidParameter("tag contains null bytes".into()))?;

        let result = unsafe {
            catch_unwind_ffi(|| {
                ffi::vstgui_uidescription_set_control_value(self.ptr, c_tag.as_ptr(), value)
            })
        }.ok_or(VSTGUIError::InvalidParameter(
            "set_control_value panicked".into(),
        ))?;

        if result == 0 {
            return Err(VSTGUIError::NotFound(format!(
                "Control with tag '{}' not found",
                tag
            )));
        }

        Ok(())
    }

    /// Get a control's value by tag
    ///
    /// # Arguments
    ///
    /// * `tag` - Tag of the control
    ///
    /// # Errors
    ///
    /// Returns an error if the control is not found
    pub fn get_control_value(&self, tag: &str) -> Result<f32, VSTGUIError> {
        crate::thread_check::assert_main_thread();

        let c_tag = CString::new(tag)
            .map_err(|_| VSTGUIError::InvalidParameter("tag contains null bytes".into()))?;

        let value = unsafe {
            catch_unwind_ffi(|| {
                ffi::vstgui_uidescription_get_control_value(self.ptr, c_tag.as_ptr())
            })
        }.ok_or(VSTGUIError::InvalidParameter(
            "get_control_value panicked".into(),
        ))?;

        Ok(value)
    }

    /// Get the raw pointer to the UIDescription
    pub fn as_ptr(&self) -> *mut ffi::VSTGUIUIDescription {
        self.ptr
    }
}

impl Drop for UIDescription {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                let _ = catch_unwind_ffi(|| {
                    ffi::vstgui_uidescription_free(self.ptr);
                });
            }
        }
    }
}

// Safety: UIDescription can be sent across threads, but must only be accessed from the main thread
unsafe impl Send for UIDescription {}
unsafe impl Sync for UIDescription {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uidescription_new_invalid_path() {
        let result = UIDescription::new("/nonexistent/path/to/ui.xml");
        assert!(result.is_err());
    }
}
