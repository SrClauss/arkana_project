use serde::{Deserialize, Serialize};

/// Controle de tempo narrativo in-world.
/// A recursao sobre sub_chain agora acontece via SurrealDB (TimelineService),
/// pois sub_chain e apenas um Thing — nao mais embutido.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct Timeline {
    pub elapsed: u32,
}

impl Timeline {
    pub fn advance_by(&mut self, offset: u32) {
        self.elapsed = self.elapsed.saturating_add(offset);
    }

    /// Avanca o tempo com base em um time_offset avulso.
    /// Para acumular uma cadeia completa, use TimelineService::total_for_chain.
    pub fn advance_with_offset(&mut self, time_offset: u32) {
        self.advance_by(time_offset);
    }
}
