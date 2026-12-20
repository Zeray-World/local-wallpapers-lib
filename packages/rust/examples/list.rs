//! 打印本机所有壁纸，演示核心 API。
use local_wallpapers::{get_wallpapers, local_wallpaper_Developer};

fn main() -> Result<(), local_wallpapers::Error> {
    let wallpapers = get_wallpapers()?;
    println!("共找到 {} 张壁纸：", wallpapers.len());
    for (name, path) in &wallpapers {
        println!("{name} -> {path}");
    }
    local_wallpaper_Developer();
    Ok(())
}
