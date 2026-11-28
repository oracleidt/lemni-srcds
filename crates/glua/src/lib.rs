pub mod minify;
pub mod syntax;

#[cfg(test)]
mod tests {
    #[test]
    fn luajit_runs() {
        let lua = mlua::Lua::new();
        let v: i64 = lua.load("local s = 0 for i = 1, 1000 do s = s + i end return s").eval().unwrap();
        assert_eq!(v, 500500);
        let ver: String = lua.load("return jit.version").eval().unwrap();
        assert!(ver.starts_with("LuaJIT"));
    }
}
