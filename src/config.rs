//  WEB APP CONFIG
// ADRESS
pub const ADDRESS: [u8; 4] = [0, 0, 0, 0];
// PORT
pub const PORT: u16 = 3000;
// terminal prind server adress
pub const SERVER_RUN_ADRES: &str = "http://localhost:";
// WEb page Tite
pub const WEB_PAGE_TITLE: &str = "AI AGENT";

// WEB PAGE ROUTES
// Index Route
pub const INDEX_ROUTE: &str = "/";
// AI Request Route
pub const AI_REQUEST_ROUTE: &str = "/ai-request";

// AI AGENT CONECTION CONFIG
// AI request URI default for local run docker container uri: "http://localhost:"
pub const AI_REQUEST_URI: &str = "http://localhost:";
// AI request port for local run docker container port: 11434
pub const AI_REQUEST_PORT: u64 = 11434;
// AI model name
pub const AI_MODEL_NAME: &str = "gemma:2b-instruct-q4_K_M";
