//! 作者彩蛋。

pub const DEVELOPER_TEXT: &str =
    "作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib";

/// 打印并返回作者信息，不影响任何核心功能。
#[allow(non_snake_case)]
pub fn local_wallpaper_Developer() -> &'static str {
    println!("{DEVELOPER_TEXT}");
    DEVELOPER_TEXT
}
