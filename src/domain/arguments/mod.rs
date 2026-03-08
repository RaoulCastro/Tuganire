#[repr(u8)]
pub enum NodeKind {
    INODE = 0x01,  // Bitmask for node types
    RANODE = 0X02, // Bitmask for node types
    CANODE = 0x04, // Bitmask for node types
    PANODE = 0x08, // Bitmask for node types
    FNODE = 0x10,  // Bitmask for node types
}

#[repr(C)]
pub struct ArgumentNode {
    id: u32,          // 4 octets
    kind: NodeKind,   // 1 octet
    author_id: u32,   // 4 octets
    session_id: u32,  // 4 octets
    created_at: u64,  // 8 octets
    text_offest: u64, // 8 octets
    text_len: u32,    // 4 octets
    rep_score: f32,   // 4 octets
}
