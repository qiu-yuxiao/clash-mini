use base64::{Engine, engine::general_purpose};
use rand::Rng;

/// 生成 WebSocket 握手密钥
#[inline]
pub fn generate_websocket_key() -> String {
    // 生成 16 字节随机数
    let mut rng = rand::rng();
    let mut key = [0u8; 16];
    rng.fill(&mut key);
    // Base64 编码
    general_purpose::STANDARD.encode(key)
}
