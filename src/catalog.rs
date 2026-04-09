//! Model catalog aligned with Handy `src-tauri/src/managers/model.rs`.

#[derive(Debug, Clone, Copy)]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    #[allow(dead_code)]
    pub description: &'static str,
    pub filename: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub size_mb: u64,
    pub is_directory: bool,
    /// `whisper` → GGML + whisper-cli; others → ONNX via transcribe-rs.
    pub engine: &'static str,
}

#[inline]
pub fn uses_whisper_cpp(m: &Model) -> bool {
    m.engine == "whisper"
}

#[inline]
pub fn transcribe_stack(m: &Model) -> &'static str {
    if uses_whisper_cpp(m) {
        "whisper-cli"
    } else {
        "onnx"
    }
}

pub const MODELS: &[Model] = &[
    Model {
        id: "small",
        name: "Whisper Small",
        description: "Fast and fairly accurate.",
        filename: "ggml-small.bin",
        url: "https://blob.handy.computer/ggml-small.bin",
        sha256: "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b",
        size_mb: 465,
        is_directory: false,
        engine: "whisper",
    },
    Model {
        id: "medium",
        name: "Whisper Medium",
        description: "Good accuracy, medium speed.",
        filename: "whisper-medium-q4_1.bin",
        url: "https://blob.handy.computer/whisper-medium-q4_1.bin",
        sha256: "79283fc1f9fe12ca3248543fbd54b73292164d8df5a16e095e2bceeaaabddf57",
        size_mb: 469,
        is_directory: false,
        engine: "whisper",
    },
    Model {
        id: "turbo",
        name: "Whisper Turbo",
        description: "Balanced accuracy and speed.",
        filename: "ggml-large-v3-turbo.bin",
        url: "https://blob.handy.computer/ggml-large-v3-turbo.bin",
        sha256: "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69",
        size_mb: 1549,
        is_directory: false,
        engine: "whisper",
    },
    Model {
        id: "large",
        name: "Whisper Large",
        description: "Good accuracy, but slow.",
        filename: "ggml-large-v3-q5_0.bin",
        url: "https://blob.handy.computer/ggml-large-v3-q5_0.bin",
        sha256: "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1",
        size_mb: 1031,
        is_directory: false,
        engine: "whisper",
    },
    Model {
        id: "breeze-asr",
        name: "Breeze ASR",
        description: "Optimized for Taiwanese Mandarin.",
        filename: "breeze-asr-q5_k.bin",
        url: "https://blob.handy.computer/breeze-asr-q5_k.bin",
        sha256: "8efbf0ce8a3f50fe332b7617da787fb81354b358c288b008d3bdef8359df64c6",
        size_mb: 1030,
        is_directory: false,
        engine: "whisper",
    },
    Model {
        id: "parakeet-tdt-0.6b-v2",
        name: "Parakeet V2",
        description: "English only.",
        filename: "parakeet-tdt-0.6b-v2-int8",
        url: "https://blob.handy.computer/parakeet-v2-int8.tar.gz",
        sha256: "ac9b9429984dd565b25097337a887bb7f0f8ac393573661c651f0e7d31563991",
        size_mb: 451,
        is_directory: true,
        engine: "parakeet",
    },
    Model {
        id: "parakeet-tdt-0.6b-v3",
        name: "Parakeet V3",
        description: "Fast EU languages.",
        filename: "parakeet-tdt-0.6b-v3-int8",
        url: "https://blob.handy.computer/parakeet-v3-int8.tar.gz",
        sha256: "43d37191602727524a7d8c6da0eef11c4ba24320f5b4730f1a2497befc2efa77",
        size_mb: 456,
        is_directory: true,
        engine: "parakeet",
    },
    Model {
        id: "moonshine-base",
        name: "Moonshine Base",
        description: "Very fast, English only.",
        filename: "moonshine-base",
        url: "https://blob.handy.computer/moonshine-base.tar.gz",
        sha256: "04bf6ab012cfceebd4ac7cf88c1b31d027bbdd3cd704649b692e2e935236b7e8",
        size_mb: 55,
        is_directory: true,
        engine: "moonshine",
    },
    Model {
        id: "moonshine-tiny-streaming-en",
        name: "Moonshine V2 Tiny",
        description: "Ultra-fast, English only.",
        filename: "moonshine-tiny-streaming-en",
        url: "https://blob.handy.computer/moonshine-tiny-streaming-en.tar.gz",
        sha256: "465addcfca9e86117415677dfdc98b21edc53537210333a3ecdb58509a80abaf",
        size_mb: 31,
        is_directory: true,
        engine: "moonshine_streaming",
    },
    Model {
        id: "moonshine-small-streaming-en",
        name: "Moonshine V2 Small",
        description: "Fast, English only.",
        filename: "moonshine-small-streaming-en",
        url: "https://blob.handy.computer/moonshine-small-streaming-en.tar.gz",
        sha256: "dbb3e1c1832bd88a4ac712f7449a136cc2c9a18c5fe33a12ed1b7cb1cfe9cdd5",
        size_mb: 99,
        is_directory: true,
        engine: "moonshine_streaming",
    },
    Model {
        id: "moonshine-medium-streaming-en",
        name: "Moonshine V2 Medium",
        description: "English only. High quality.",
        filename: "moonshine-medium-streaming-en",
        url: "https://blob.handy.computer/moonshine-medium-streaming-en.tar.gz",
        sha256: "07a66f3bff1c77e75a2f637e5a263928a08baae3c29c4c053fc968a9a9373d13",
        size_mb: 192,
        is_directory: true,
        engine: "moonshine_streaming",
    },
    Model {
        id: "sense-voice-int8",
        name: "SenseVoice",
        description: "Chinese, English, Japanese, Korean, Cantonese.",
        filename: "sense-voice-int8",
        url: "https://blob.handy.computer/sense-voice-int8.tar.gz",
        sha256: "171d611fe5d353a50bbb741b6f3ef42559b1565685684e9aa888ef563ba3e8a4",
        size_mb: 152,
        is_directory: true,
        engine: "sense_voice",
    },
    Model {
        id: "gigaam-v3-e2e-ctc",
        name: "GigaAM v3",
        description: "Russian speech recognition.",
        filename: "giga-am-v3-int8",
        url: "https://blob.handy.computer/giga-am-v3-int8.tar.gz",
        sha256: "d872462268430db140b69b72e0fc4b787b194c1dbe51b58de39444d55b6da45b",
        size_mb: 151,
        is_directory: true,
        engine: "gigaam",
    },
    Model {
        id: "canary-180m-flash",
        name: "Canary 180M Flash",
        description: "Very fast multilingual (en, de, es, fr).",
        filename: "canary-180m-flash",
        url: "https://blob.handy.computer/canary-180m-flash.tar.gz",
        sha256: "6d9cfca6118b296e196eaedc1c8fa9788305a7b0f1feafdb6dc91932ab6e53f7",
        size_mb: 146,
        is_directory: true,
        engine: "canary",
    },
    Model {
        id: "canary-1b-v2",
        name: "Canary 1B v2",
        description: "Accurate multilingual EU languages.",
        filename: "canary-1b-v2",
        url: "https://blob.handy.computer/canary-1b-v2.tar.gz",
        sha256: "02305b2a25f9cf3e7deaffa7f94df00efa44f442cd55c101c2cb9c000f904666",
        size_mb: 691,
        is_directory: true,
        engine: "canary",
    },
    Model {
        id: "cohere-int8",
        name: "Cohere",
        description: "Large multilingual model.",
        filename: "cohere-int8",
        url: "https://blob.handy.computer/cohere-int8.tar.gz",
        sha256: "ea2257d52434f3644574f187dcdcf666e302cd11b92866116ab8e14cd9c887f0",
        size_mb: 1708,
        is_directory: true,
        engine: "cohere",
    },
];

pub fn by_id(model_id: &str) -> Option<&'static Model> {
    let mid = model_id.trim().to_lowercase();
    MODELS.iter().find(|m| m.id == mid)
}
