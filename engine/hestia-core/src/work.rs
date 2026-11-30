pub(crate) struct WorkBudget {
    limit: usize,
    used: usize,
}

impl WorkBudget {
    pub(crate) fn new(limit: usize) -> Self {
        Self { limit, used: 0 }
    }

    pub(crate) fn remaining(&self) -> usize {
        self.limit.saturating_sub(self.used)
    }

    pub(crate) fn limit(&self) -> usize {
        self.limit
    }

    pub(crate) fn used(&self) -> usize {
        self.used
    }

    pub(crate) fn charge(&mut self, units: usize) {
        self.used += units;
    }

    pub(crate) fn advance_at_rate<T>(
        &mut self,
        visits_per_unit: usize,
        advance: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if visits_per_unit == 1 {
            return advance(self);
        }
        let mut scaled = Self::new(self.remaining().saturating_mul(visits_per_unit));
        let result = advance(&mut scaled);
        self.charge(scaled.used().div_ceil(visits_per_unit));
        result
    }

    pub(crate) fn try_charge(&mut self, units: usize) -> bool {
        if units > self.remaining() {
            return false;
        }
        self.charge(units);
        true
    }
}
