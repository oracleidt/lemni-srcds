use a2s::{InfoSource, PlayerEntry, ServerInfo};

#[derive(Default)]
pub struct QueryState {
    pub info: ServerInfo,
    pub players: Vec<PlayerEntry>,
    pub rules: Vec<(String, String)>,
}

impl InfoSource for QueryState {
    fn info(&self) -> ServerInfo {
        self.info.clone()
    }
    fn players(&self) -> Vec<PlayerEntry> {
        self.players.clone()
    }
    fn rules(&self) -> Vec<(String, String)> {
        self.rules.clone()
    }
}
