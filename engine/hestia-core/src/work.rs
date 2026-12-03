#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub struct WorkMeasure {
    pub units: usize,
    pub ms: f64,
}

impl WorkMeasure {
    pub(crate) fn record(&mut self, units: usize, ms: f64) {
        self.units += units;
        self.ms += ms;
    }

    pub(crate) fn since(self, before: Self) -> Self {
        Self { units: self.units - before.units, ms: (self.ms - before.ms).max(0.0) }
    }

    pub(crate) fn record_exclusive(&mut self, units: usize, ms: f64, nested: Self) {
        self.record(units - nested.units, (ms - nested.ms).max(0.0));
    }
}

#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkByKind {
    pub loose: WorkMeasure,
    pub edit: WorkMeasure,
    pub stability: WorkMeasure,
    pub connectivity: WorkMeasure,
    pub search_setup: WorkMeasure,
    pub body_planning: WorkMeasure,
    pub body_formation: WorkMeasure,
    pub release: WorkMeasure,
    pub collider_build: WorkMeasure,
    pub retirement: WorkMeasure,
    pub impact_fracture: WorkMeasure,
}

impl WorkByKind {
    pub(crate) fn total(&self) -> WorkMeasure {
        let mut total = WorkMeasure::default();
        for sample in [
            self.edit, self.stability, self.connectivity, self.search_setup, self.body_planning,
            self.body_formation, self.release, self.collider_build, self.retirement, self.impact_fracture, self.loose,
        ] {
            total.record(sample.units, sample.ms);
        }
        total
    }
}

#[derive(Clone, Copy)]
pub(crate) struct WorkPrice {
    numerator: usize,
    denominator: usize,
}

impl WorkPrice {
    pub(crate) const fn new(numerator: usize, denominator: usize) -> Self {
        assert!(numerator > 0 && denominator > 0);
        Self { numerator, denominator }
    }

    pub(crate) const fn scaled(self, factor: Self) -> Self {
        Self::new(self.numerator * factor.numerator, self.denominator * factor.denominator)
    }

    pub(crate) fn units(self, operations: usize) -> usize {
        operations.saturating_mul(self.numerator).div_ceil(self.denominator)
    }

    pub(crate) fn operations(self, units: usize) -> usize {
        units.saturating_mul(self.denominator) / self.numerator
    }
}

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
        assert!(units <= self.remaining(), "work exceeded its step allocation");
        self.used += units;
    }

    pub(crate) fn with_allowance<T>(
        &mut self,
        units: usize,
        run: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let mut slice = Self::new(units.min(self.remaining()));
        let result = run(&mut slice);
        self.charge(slice.used());
        result
    }

    pub(crate) fn with_price<T>(
        &mut self,
        price: WorkPrice,
        run: impl FnOnce(&mut Self) -> T,
    ) -> T {
        self.with_price_limit(price, usize::MAX, run).0
    }

    pub(crate) fn with_price_limit<T>(
        &mut self,
        price: WorkPrice,
        operation_limit: usize,
        run: impl FnOnce(&mut Self) -> T,
    ) -> (T, usize) {
        let mut operations = Self::new(price.operations(self.remaining()).min(operation_limit));
        let result = run(&mut operations);
        self.charge(price.units(operations.used()));
        (result, operations.used())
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
