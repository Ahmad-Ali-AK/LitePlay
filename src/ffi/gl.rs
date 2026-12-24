use std::ffi::{c_char, c_int, c_uint, c_void};

pub const GL_FRAMEBUFFER_BINDING: c_uint = 0x8CA6;

#[link(name = "EGL")]
extern "C" {
    fn eglGetCurrentContext() -> *mut c_void;
    fn eglGetProcAddress(procname: *const c_char) -> *mut c_void;
}

#[link(name = "GLX")]
extern "C" {
    fn glXGetCurrentContext() -> *mut c_void;
    fn glXGetProcAddressARB(procname: *const c_char) -> *mut c_void;
}

/// Resolves OpenGL function pointers for libmpv using EGL (Wayland & modern X11 GTK4)
/// with automatic fallback to GLX if a GLX context is current.
pub unsafe extern "C" fn get_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    if !eglGetCurrentContext().is_null() {
        let p = eglGetProcAddress(name);
        if !p.is_null() {
            return p;
        }
    }
    if !glXGetCurrentContext().is_null() {
        let p = glXGetProcAddressARB(name);
        if !p.is_null() {
            return p;
        }
    }
    let p = eglGetProcAddress(name);
    if !p.is_null() {
        return p;
    }
    glXGetProcAddressARB(name)
}

/// Queries the currently bound OpenGL framebuffer object (needed by GtkGLArea).
pub unsafe fn current_framebuffer() -> c_int {
    type GlGetIntegervFn = unsafe extern "C" fn(c_uint, *mut c_int);
    let sym = get_proc_address(std::ptr::null_mut(), b"glGetIntegerv\0".as_ptr() as *const c_char);
    if sym.is_null() {
        return 0;
    }
    let gl_get_integerv: GlGetIntegervFn = std::mem::transmute(sym);
    let mut fbo: c_int = 0;
    gl_get_integerv(GL_FRAMEBUFFER_BINDING, &mut fbo);
    fbo
}
