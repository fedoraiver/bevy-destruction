/// 断口和破坏特效都用固定的 FNV-1a 算法生成可复现的种子。
/// 各调用方保留自己的字段顺序、分隔符和坐标量化规则。
pub(crate) fn fracture_seed(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}
