//! Low level bindings to Lua 5.4/5.3/5.2/5.1 (including LuaJIT) and Luau.

#![allow(non_camel_case_types, non_snake_case, dead_code)]
#![allow(clippy::missing_safety_doc)]
#![doc(test(attr(deny(warnings))))]
#![cfg_attr(docsrs, feature(doc_cfg))]

use std::os::raw::c_int;

#[cfg(all(feature = "luajit", target_arch = "x86_64"))]
mod gmx87 {
    use core::arch::asm;

    #[inline(always)]
    fn with_cw<F: FnOnce() -> f64>(cw: u16, f: F) -> f64 {
        let mut old: u16 = 0;
        unsafe { asm!("fnstcw word ptr [{0}]", in(reg) &mut old as *mut u16, options(nostack)) };
        if old != cw {
            unsafe { asm!("fldcw word ptr [{0}]", in(reg) &cw as *const u16, options(nostack)) };
        }
        let r = f();
        if old != cw {
            unsafe { asm!("fldcw word ptr [{0}]", in(reg) &old as *const u16, options(nostack)) };
        }
        r
    }

    pub const PC53: u16 = 0x027f;
    pub const PC64: u16 = 0x037f;

    macro_rules! x87 {
        ($cw:expr, $x:expr, $($ins:literal),*) => {{
            let mut v: f64 = $x;
            let p = &mut v as *mut f64;
            with_cw($cw, || unsafe {
                asm!("fld qword ptr [{p}]", $($ins,)* "fstp qword ptr [{p}]", p = in(reg) p, out("ax") _, options(nostack));
                *p
            })
        }};
    }

    fn huge_trig(x: f64, op: u8) -> f64 {
        let mut v = x;
        let p = &mut v as *mut f64;
        with_cw(PC53, || {
            unsafe {
                match op {
                    0 => asm!("fld qword ptr [{p}]", "fldpi", "fadd st(0), st(0)", "fxch st(1)", "2:", "fprem1", "fnstsw ax", "test ah, 4", "jnz 2b", "fstp st(1)", "fsin", "fstp qword ptr [{p}]", p = in(reg) p, out("ax") _, options(nostack)),
                    1 => asm!("fld qword ptr [{p}]", "fldpi", "fadd st(0), st(0)", "fxch st(1)", "2:", "fprem1", "fnstsw ax", "test ah, 4", "jnz 2b", "fstp st(1)", "fcos", "fstp qword ptr [{p}]", p = in(reg) p, out("ax") _, options(nostack)),
                    _ => asm!("fld qword ptr [{p}]", "fldpi", "fadd st(0), st(0)", "fxch st(1)", "2:", "fprem1", "fnstsw ax", "test ah, 4", "jnz 2b", "fstp st(1)", "fptan", "fstp st(0)", "fstp qword ptr [{p}]", p = in(reg) p, out("ax") _, options(nostack)),
                }
                *p
            }
        })
    }

    pub fn trig(x: f64, op: u8) -> f64 {
        if !x.is_finite() {
            return f64::NAN;
        }
        if x.abs() >= 9.223372036854775808e18 {
            return huge_trig(x, op);
        }
        match op {
            0 => x87!(PC53, x, "fsin"),
            1 => x87!(PC53, x, "fcos"),
            _ => x87!(PC53, x, "fptan", "fstp st(0)"),
        }
    }

    pub fn asin(x: f64, cw: u16) -> f64 {
        x87!(cw, x, "fld st(0)", "fmul st(0), st(0)", "fld1", "fsubrp st(1), st(0)", "fsqrt", "fpatan")
    }
    pub fn acos(x: f64, cw: u16) -> f64 {
        x87!(cw, x, "fld st(0)", "fmul st(0), st(0)", "fld1", "fsubrp st(1), st(0)", "fsqrt", "fxch st(1)", "fpatan")
    }
    pub fn atan(x: f64) -> f64 {
        x87!(PC53, x, "fld1", "fpatan")
    }
    pub fn log10(x: f64) -> f64 {
        x87!(PC53, x, "fldlg2", "fxch st(1)", "fyl2x")
    }
    pub fn exp(x: f64) -> f64 {
        if !x.is_finite() || x.abs() > 1000.0 {
            return x.exp();
        }
        x87!(PC64, x, "fldl2e", "fmulp st(1), st(0)", "fld st(0)", "frndint", "fsub st(1), st(0)", "fxch st(1)", "f2xm1", "fld1", "faddp st(1), st(0)", "fscale", "fstp st(1)")
    }
    pub fn sinh(x: f64) -> f64 {
        if !x.is_finite() || x.abs() > 700.0 || x.abs() < 1e-5 {
            return x.sinh();
        }
        x87!(PC64, x, "fldl2e", "fmulp st(1), st(0)", "fld st(0)", "frndint", "fsub st(1), st(0)", "fxch st(1)", "f2xm1", "fld1", "faddp st(1), st(0)", "fscale", "fstp st(1)", "fld1", "fdiv st(0), st(1)", "fsubp st(1), st(0)", "fld1", "fadd st(0), st(0)", "fdivp st(1), st(0)")
    }
    pub fn cosh(x: f64) -> f64 {
        if !x.is_finite() || x.abs() > 700.0 {
            return x.cosh();
        }
        x87!(PC64, x, "fldl2e", "fmulp st(1), st(0)", "fld st(0)", "frndint", "fsub st(1), st(0)", "fxch st(1)", "f2xm1", "fld1", "faddp st(1), st(0)", "fscale", "fstp st(1)", "fld1", "fdiv st(0), st(1)", "faddp st(1), st(0)", "fld1", "fadd st(0), st(0)", "fdivp st(1), st(0)")
    }
    pub fn tanh(x: f64) -> f64 {
        if !x.is_finite() || x.abs() > 40.0 || x.abs() < 1e-5 {
            return x.tanh();
        }
        x87!(PC64, x, "fadd st(0), st(0)", "fldl2e", "fmulp st(1), st(0)", "fld st(0)", "frndint", "fsub st(1), st(0)", "fxch st(1)", "f2xm1", "fld1", "faddp st(1), st(0)", "fscale", "fstp st(1)", "fld1", "fsub st(1), st(0)", "fadd st(0), st(0)", "fadd st(0), st(1)", "fdivp st(1), st(0)")
    }
    pub fn atan2(y: f64, x: f64) -> f64 {
        let mut v = y;
        let w = x;
        let p = &mut v as *mut f64;
        with_cw(PC53, || unsafe {
            asm!("fld qword ptr [{p}]", "fld qword ptr [{q}]", "fpatan", "fstp qword ptr [{p}]", p = in(reg) p, q = in(reg) &w as *const f64, options(nostack));
            *p
        })
    }
}

#[cfg(all(feature = "luajit", target_arch = "x86_64"))]
mod gmmath {
    pub fn sin(x: f64) -> f64 { super::gmx87::trig(x, 0) }
    pub fn cos(x: f64) -> f64 { super::gmx87::trig(x, 1) }
    pub fn tan(x: f64) -> f64 { super::gmx87::trig(x, 2) }
    pub fn asin_i(x: f64) -> f64 { super::gmx87::asin(x, super::gmx87::PC64) }
    pub fn asin_j(x: f64) -> f64 { super::gmx87::asin(x, super::gmx87::PC53) }
    pub fn acos_i(x: f64) -> f64 { super::gmx87::acos(x, super::gmx87::PC64) }
    pub fn acos_j(x: f64) -> f64 { super::gmx87::acos(x, super::gmx87::PC53) }
    pub use super::gmx87::{atan, atan2, cosh, exp, log10, sinh, tanh};
}

#[cfg(all(feature = "luajit", not(target_arch = "x86_64")))]
mod gmmath {
    pub fn sin(x: f64) -> f64 { x.sin() }
    pub fn cos(x: f64) -> f64 { x.cos() }
    pub fn tan(x: f64) -> f64 { x.tan() }
    pub fn asin_i(x: f64) -> f64 { x.asin() }
    pub fn asin_j(x: f64) -> f64 { x.asin() }
    pub fn acos_i(x: f64) -> f64 { x.acos() }
    pub fn acos_j(x: f64) -> f64 { x.acos() }
    pub fn atan(x: f64) -> f64 { x.atan() }
    pub fn atan2(y: f64, x: f64) -> f64 { y.atan2(x) }
    pub fn sinh(x: f64) -> f64 { x.sinh() }
    pub fn cosh(x: f64) -> f64 { x.cosh() }
    pub fn tanh(x: f64) -> f64 { x.tanh() }
    pub fn exp(x: f64) -> f64 { x.exp() }
    pub fn log10(x: f64) -> f64 { x.log10() }
}

#[cfg(feature = "luajit")]
macro_rules! gm_export {
    ($($name:ident => $f:path),* $(,)?) => {
        $(#[no_mangle]
        pub extern "C" fn $name(x: f64) -> f64 { $f(x) })*
    };
}

#[cfg(feature = "luajit")]
gm_export! {
    lj_vm_x87sin => gmmath::sin,
    lj_vm_x87cos => gmmath::cos,
    lj_vm_x87tan => gmmath::tan,
    lj_vm_gm_asin_i => gmmath::asin_i,
    lj_vm_gm_asin_j => gmmath::asin_j,
    lj_vm_gm_acos_i => gmmath::acos_i,
    lj_vm_gm_acos_j => gmmath::acos_j,
    lj_vm_gm_atan => gmmath::atan,
    lj_vm_gm_sinh => gmmath::sinh,
    lj_vm_gm_cosh => gmmath::cosh,
    lj_vm_gm_tanh => gmmath::tanh,
    lj_vm_gm_exp => gmmath::exp,
    lj_vm_gm_log10 => gmmath::log10,
}

#[cfg(feature = "luajit")]
#[no_mangle]
pub extern "C" fn lj_vm_gm_atan2(y: f64, x: f64) -> f64 {
    gmmath::atan2(y, x)
}

#[cfg(any(feature = "lua54", doc))]
pub use lua54::*;

#[cfg(any(feature = "lua53", doc))]
pub use lua53::*;

#[cfg(any(feature = "lua52", doc))]
pub use lua52::*;

#[cfg(any(feature = "lua51", feature = "luajit", doc))]
pub use lua51::*;

#[cfg(any(feature = "luau", doc))]
pub use luau::*;

#[cfg(any(feature = "lua54", feature = "lua53", feature = "lua52"))]
#[doc(hidden)]
pub const LUA_MAX_UPVALUES: c_int = 255;

#[cfg(any(feature = "lua51", feature = "luajit"))]
#[doc(hidden)]
pub const LUA_MAX_UPVALUES: c_int = 60;

#[cfg(feature = "luau")]
#[doc(hidden)]
pub const LUA_MAX_UPVALUES: c_int = 200;

// I believe `luaL_traceback` < 5.4 requires this much free stack to not error.
// 5.4 uses `luaL_Buffer`
#[doc(hidden)]
pub const LUA_TRACEBACK_STACK: c_int = 11;

// Copied from https://github.com/rust-lang/rust/blob/master/library/std/src/sys/pal/common/alloc.rs
// The minimum alignment guaranteed by the architecture. This value is used to
// add fast paths for low alignment values.
#[cfg(any(
    target_arch = "x86",
    target_arch = "arm",
    target_arch = "m68k",
    target_arch = "csky",
    target_arch = "mips",
    target_arch = "mips32r6",
    target_arch = "powerpc",
    target_arch = "powerpc64",
    target_arch = "sparc",
    target_arch = "wasm32",
    target_arch = "hexagon",
    all(target_arch = "riscv32", not(any(target_os = "espidf", target_os = "zkvm"))),
    all(target_arch = "xtensa", not(target_os = "espidf")),
))]
#[doc(hidden)]
pub const SYS_MIN_ALIGN: usize = 8;
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "loongarch64",
    target_arch = "mips64",
    target_arch = "mips64r6",
    target_arch = "s390x",
    target_arch = "sparc64",
    target_arch = "riscv64",
    target_arch = "wasm64",
))]
#[doc(hidden)]
pub const SYS_MIN_ALIGN: usize = 16;
// The allocator on the esp-idf and zkvm platforms guarantee 4 byte alignment.
#[cfg(any(
    all(target_arch = "riscv32", any(target_os = "espidf", target_os = "zkvm")),
    all(target_arch = "xtensa", target_os = "espidf"),
))]
#[doc(hidden)]
pub const SYS_MIN_ALIGN: usize = 4;

#[macro_use]
mod macros;

#[cfg(any(feature = "lua54", doc))]
#[cfg_attr(docsrs, doc(cfg(feature = "lua54")))]
pub mod lua54;

#[cfg(any(feature = "lua53", doc))]
#[cfg_attr(docsrs, doc(cfg(feature = "lua53")))]
pub mod lua53;

#[cfg(any(feature = "lua52", doc))]
#[cfg_attr(docsrs, doc(cfg(feature = "lua52")))]
pub mod lua52;

#[cfg(any(feature = "lua51", feature = "luajit", doc))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "lua51", feature = "luajit"))))]
pub mod lua51;

#[cfg(any(feature = "luau", doc))]
#[cfg_attr(docsrs, doc(cfg(feature = "luau")))]
pub mod luau;
