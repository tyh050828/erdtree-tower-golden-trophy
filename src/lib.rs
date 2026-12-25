//! 黄金树爬塔创意工坊条目：激昂卢恩熊 · 你是黄金奖杯？（四独立 Boss 合集）
//! 按 Erdtree Tower Plugin SDK v1 注册玩法扩展。宿主扫描 `plugins/` 时调用
//! `erdtree_tower_plugin_init`。

use std::ffi::c_char;

const API_VERSION: u32 = 1;
const SCOPE_GAMEPLAY: u32 = 1;

#[repr(C)]
pub struct TowerModDesc {
    pub id: *const c_char,
    pub version: *const c_char,
    pub name: *const c_char,
    pub author: *const c_char,
    pub scope: u32,
}

#[repr(C)]
pub struct TowerPluginApiV1 {
    pub api_version: u32,
    pub struct_size: u32,
    pub register_mod: extern "C" fn(*const TowerModDesc) -> i32,
    pub log_message: extern "C" fn(i32, *const c_char),
}

#[unsafe(no_mangle)]
pub extern "C" fn erdtree_tower_plugin_init(api: *const TowerPluginApiV1) -> i32 {
    if api.is_null() {
        return -1;
    }
    let host = unsafe { &*api };
    if host.api_version != API_VERSION {
        return -2;
    }
    let desc = TowerModDesc {
        id: c"tyh050828.golden_trophy".as_ptr(),
        version: c"1.4.0".as_ptr(),
        name: c"激昂卢恩熊 · 你是黄金奖杯？".as_ptr(),
        author: c"蓝波大人".as_ptr(),
        scope: SCOPE_GAMEPLAY,
    };
    let handle = (host.register_mod)(&desc);
    if handle <= 0 {
        return handle;
    }
    (host.log_message)(handle, c"golden trophy v1.4.0 (4-boss v152) loaded".as_ptr());
    0
}

#[cfg(test)]
mod tests {
    #[test]
    fn manifest_matches_plugin() {
        let manifest = include_str!("../erdtree-tower-mod.json");
        assert!(manifest.contains("\"id\": \"tyh050828.golden_trophy\""));
        assert!(manifest.contains("\"name\": \"激昂卢恩熊 · 你是黄金奖杯？\""));
        assert!(manifest.contains("\"version\": \"1.4.0\""));
        assert!(manifest.contains("3.0.0 测试版 v152"));
        assert!(manifest.contains("#139 “艾尔登之王”阿褪"));
        assert!(manifest.contains("#140 黄金树圣卫"));
        assert!(manifest.contains("如果你在雾林听见咆哮，别喝药，别回头，跑。"));
    }
}
