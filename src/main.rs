use macroquad::prelude::*;
use std::f32::consts::PI;

// 画像を読み込む補助関数（ファイルがない場合はNoneを返す）
async fn load_compass_texture(path: &str) -> Option<Texture2D> {
    load_texture(path).await.ok()
}

#[macroquad::main("Compass Simulation")]
async fn main() {
    // 1. 画像の読み込み（非同期）
    let face_texture = load_compass_texture("compass_face.png").await;
    let needle_texture = load_compass_texture("compass_needle.png").await;

    loop {
        // 画面をクリア（背景色：少し明るいグレー）
        clear_background(Color::new(0.9, 0.9, 0.9, 1.0));

        // 画面の中心座標を計算
        let center_x = screen_width() / 2.0;
        let center_y = screen_height() / 2.0;

        // マウスの現在位置を取得
        let (mouse_x, mouse_y) = mouse_position();

        // 中心からマウスへの差分
        let dx = mouse_x - center_x;
        let dy = mouse_y - center_y;

        // 逆正接関数 (atan2) で角度（ラジアン）を計算
        let angle_rad = dy.atan2(dx);

        // --- 1. 盤面（背景）の描画 ---
        if let Some(ref face) = face_texture {
            // 画像がある場合
            draw_texture_ex(
                face,
                center_x - face.width() / 2.0,
                center_y - face.height() / 2.0,
                WHITE,
                DrawTextureParams::default(),
            );
        } else {
            // 画像がない場合の代わり（グレーの円）
            draw_circle(center_x, center_y, 150.0, Color::new(0.3, 0.3, 0.3, 1.0));
        }

        // --- 2. 針の描画 ---
        if let Some(ref needle) = needle_texture {
            // 画像がある場合：マウスの角度に合わせて回転させて描画
            draw_texture_ex(
                needle,
                center_x - needle.width() / 2.0,
                center_y - needle.height() / 2.0,
                WHITE,
                DrawTextureParams {
                    // 上（北）を基準にするため、角度を補正 (+PI/2)
                    rotation: angle_rad + (PI / 2.0),
                    ..Default::default()
                },
            );
        } else {
            // 画像がない場合の代わり（中心からマウスの方向へ伸びる赤い線）
            // 針の長さを150ピクセルに固定するための計算
            let needle_length = 150.0;
            let end_x = center_x + angle_rad.cos() * needle_length;
            let end_y = center_y + angle_rad.sin() * needle_length;

            draw_line(center_x, center_y, end_x, end_y, 4.0, RED);
        }

        // 次のフレームまで待機
        next_frame().await
    }
}