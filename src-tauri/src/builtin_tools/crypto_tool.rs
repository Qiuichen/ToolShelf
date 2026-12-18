use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha512};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAGIC: &[u8; 8] = b"TSLOCK01";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHashResult {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub md5: String,
    pub sha256: String,
    pub sha512: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCryptoResult {
    pub output_path: String,
    pub size_bytes: u64,
    pub summary: String,
}

/// Pure-Rust MD5 (RFC 1321) — zero extra crates
struct Md5 {
    s: [u32; 4],
    buf: [u8; 64],
    len: usize,
    total_bits: u64,
}

impl Md5 {
    fn new() -> Self {
        Self {
            s: [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476],
            buf: [0; 64],
            len: 0,
            total_bits: 0,
        }
    }

    fn update(&mut self, data: &[u8]) {
        self.total_bits = self.total_bits.wrapping_add((data.len() as u64) * 8);
        let mut i = 0;
        while i < data.len() {
            let take = (64 - self.len).min(data.len() - i);
            self.buf[self.len..self.len + take].copy_from_slice(&data[i..i + take]);
            self.len += take;
            i += take;
            if self.len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.len = 0;
            }
        }
    }

    fn finalize(mut self) -> [u8; 16] {
        let bits = self.total_bits;
        self.buf[self.len] = 0x80;
        self.len += 1;
        if self.len > 56 {
            for b in &mut self.buf[self.len..64] {
                *b = 0;
            }
            let block = self.buf;
            self.compress(&block);
            self.len = 0;
        }
        for b in &mut self.buf[self.len..56] {
            *b = 0;
        }
        self.buf[56..64].copy_from_slice(&bits.to_le_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = [0u8; 16];
        for (i, &word) in self.s.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        const S: [u32; 64] = [
            7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20,
            5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
            6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
        ];
        const K: [u32; 64] = [
            0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
            0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
            0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
            0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
            0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
            0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
            0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
            0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
            0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
            0xeb86d391,
        ];
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        let (mut a, mut b, mut c, mut d) = (self.s[0], self.s[1], self.s[2], self.s[3]);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | ((!b) & d), i),
                16..=31 => ((d & b) | ((!d) & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | (!d)), (7 * i) % 16),
            };
            let f = f.wrapping_add(a).wrapping_add(K[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        self.s[0] = self.s[0].wrapping_add(a);
        self.s[1] = self.s[1].wrapping_add(b);
        self.s[2] = self.s[2].wrapping_add(c);
        self.s[3] = self.s[3].wrapping_add(d);
    }
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn hash_files(paths: &[String]) -> Result<Vec<FileHashResult>, String> {
    if paths.is_empty() {
        return Err("请至少选择一个文件".to_string());
    }
    let mut results = Vec::new();
    let mut buf = vec![0u8; 64 * 1024];
    for p in paths {
        let path = Path::new(p);
        if !path.is_file() {
            continue;
        }
        let meta = fs::metadata(path).map_err(|e| format!("无法读取 {}: {}", p, e))?;
        let file = File::open(path).map_err(|e| format!("无法打开 {}: {}", p, e))?;
        let mut reader = BufReader::new(file);
        let mut md5 = Md5::new();
        let mut sha256 = Sha256::new();
        let mut sha512 = Sha512::new();
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            let chunk = &buf[..n];
            md5.update(chunk);
            sha256.update(chunk);
            sha512.update(chunk);
        }
        results.push(FileHashResult {
            path: p.clone(),
            file_name: path
                .file_name()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_else(|| p.clone()),
            size_bytes: meta.len(),
            md5: to_hex(&md5.finalize()),
            sha256: to_hex(&sha256.finalize()),
            sha512: to_hex(&sha512.finalize()),
        });
    }
    Ok(results)
}

fn derive_file_key(password: &str, salt: &[u8; 16]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(salt);
    h.update(password.as_bytes());
    let mut acc: [u8; 32] = h.finalize().into();
    for _ in 0..60_000 {
        let mut next = Sha256::new();
        next.update(acc);
        next.update(salt);
        acc = next.finalize().into();
    }
    acc
}

fn random_bytes(len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_le_bytes()
        .to_vec();
    seed.extend_from_slice(&std::process::id().to_le_bytes());
    let mut counter: u64 = 0;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(&seed);
        h.update(counter.to_le_bytes());
        out.extend_from_slice(&h.finalize());
        counter += 1;
    }
    out.truncate(len);
    out
}

fn unique_output_path(base: PathBuf) -> PathBuf {
    if !base.exists() {
        return base;
    }
    let parent = base.parent().unwrap_or_else(|| Path::new("."));
    let stem = base
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let ext = base
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..1000 {
        let cand = parent.join(format!("{}_{}{}", stem, i, ext));
        if !cand.exists() {
            return cand;
        }
    }
    base
}

pub fn encrypt_file(input_path: &str, password: &str) -> Result<FileCryptoResult, String> {
    let pwd = password.trim();
    if pwd.len() < 4 {
        return Err("请设置至少 4 位加密口令".to_string());
    }
    let src = Path::new(input_path);
    if !src.is_file() {
        return Err("请选择有效的本地文件".to_string());
    }
    let meta = fs::metadata(src).map_err(|e| e.to_string())?;
    if meta.len() > 256 * 1024 * 1024 {
        return Err("单文件加密上限为 256 MB，超大文件建议先分卷压缩".to_string());
    }
    let plaintext = fs::read(src).map_err(|e| format!("读取文件失败: {}", e))?;
    let mut salt = [0u8; 16];
    salt.copy_from_slice(&random_bytes(16));
    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(&random_bytes(12));

    let key = derive_file_key(pwd, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "初始化加密器失败".to_string())?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plaintext.as_ref())
        .map_err(|_| "AES-256-GCM 加密失败".to_string())?;

    let mut out_bytes = Vec::with_capacity(8 + 16 + 12 + ciphertext.len());
    out_bytes.extend_from_slice(MAGIC);
    out_bytes.extend_from_slice(&salt);
    out_bytes.extend_from_slice(&nonce_bytes);
    out_bytes.extend_from_slice(&ciphertext);

    let out_path = unique_output_path(PathBuf::from(format!("{}.tslock", input_path)));
    fs::write(&out_path, &out_bytes).map_err(|e| format!("写出加密文件失败: {}", e))?;

    Ok(FileCryptoResult {
        output_path: out_path.to_string_lossy().to_string(),
        size_bytes: out_bytes.len() as u64,
        summary: format!(
            "已使用 AES-256-GCM 加密生成 {}",
            out_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        ),
    })
}

pub fn decrypt_file(input_path: &str, password: &str) -> Result<FileCryptoResult, String> {
    let pwd = password.trim();
    if pwd.is_empty() {
        return Err("请输入解密口令".to_string());
    }
    let src = Path::new(input_path);
    if !src.is_file() {
        return Err("请选择有效的 .tslock 加密文件".to_string());
    }
    let data = fs::read(src).map_err(|e| format!("读取加密文件失败: {}", e))?;
    if data.len() < 36 || &data[0..8] != MAGIC {
        return Err("文件头不匹配：这不是由 ToolShelf 加密的 .tslock 文件".to_string());
    }
    let mut salt = [0u8; 16];
    salt.copy_from_slice(&data[8..24]);
    let nonce_bytes = &data[24..36];
    let ciphertext = &data[36..];

    let key = derive_file_key(pwd, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "初始化解密器失败".to_string())?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(nonce_bytes), ciphertext)
        .map_err(|_| "解密失败：口令错误或文件已被篡改".to_string())?;

    let stripped = input_path
        .strip_suffix(".tslock")
        .unwrap_or(input_path)
        .to_string();
    let out_path = unique_output_path(PathBuf::from(if stripped == input_path {
        format!("{}.decrypted", input_path)
    } else {
        stripped
    }));
    fs::write(&out_path, &plaintext).map_err(|e| format!("写出解密文件失败: {}", e))?;

    Ok(FileCryptoResult {
        output_path: out_path.to_string_lossy().to_string(),
        size_bytes: plaintext.len() as u64,
        summary: format!(
            "解密校验通过，已还原至 {}",
            out_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        ),
    })
}
