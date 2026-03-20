use crate::state::ship::{Ship, ShipContext};
use crate::types::resource::Resource;
use std::collections::HashMap;
use strum::IntoEnumIterator;

#[derive(Debug, Default)]
pub struct ResourceReport {
    pub grids: HashMap<Resource, GridReport>,
}

impl ResourceReport {
    pub fn module_stat(&self, resource: Resource, index: usize) -> Option<&ModuleReport> {
        self.grids.get(&resource)?.modules.get(&index)
    }
}

#[derive(Debug, Default)]
pub struct GridReport {
    pub total_demand: f32,
    pub total_available: f32,
    pub total_produced: f32,
    pub total_charged: f32,
    pub total_discharged: f32,
    pub modules: HashMap<usize, ModuleReport>,
}

#[derive(Debug, Default, Clone)]
pub struct ModuleReport {
    pub requested: f32,
    pub consumed: f32,
    pub available: f32,
    pub produced: f32,
    pub storage_requested: f32,
    pub storage_charged: f32,
    pub storage_available: f32,
    pub storage_discharged: f32,
    pub consumption_priority: Option<i32>,
    pub production_priority: Option<i32>,
    pub storage_priority: Option<i32>,
}

struct Throughput {
    index: usize,
    priority: i32,
    amount: f32,
}

impl Ship {
    pub fn manage_resources(&mut self, ctx: &ShipContext) {
        let mut report = ResourceReport::default();

        for resource in Resource::iter() {
            if let Some(grid) = self.distribute(ctx, resource) {
                report.grids.insert(resource, grid);
            }
        }

        self.resource_report = report;
    }

    pub fn resource_report(&self) -> &ResourceReport {
        &self.resource_report
    }

    fn distribute(&mut self, ctx: &ShipContext, resource: Resource) -> Option<GridReport> {
        let module_ctx = ctx.module_context();

        let mut demands = Vec::new();
        let mut supplies = Vec::new();
        let mut charge_slots = Vec::new();
        let mut discharge_slots = Vec::new();
        let mut modules: HashMap<usize, ModuleReport> = HashMap::new();

        let mut total_demand = 0.0;
        let mut total_available = 0.0;

        for (i, module) in self.modules.iter().enumerate() {
            if let Some(consumer) = module.as_consumer() {
                let requested = consumer.requested(&module_ctx, resource);
                if requested > 0.0 {
                    let priority = consumer.consumption_priority(&module_ctx);
                    demands.push(Throughput {
                        index: i,
                        priority,
                        amount: requested,
                    });
                    let entry = modules.entry(i).or_default();
                    entry.consumption_priority = Some(priority);
                    entry.requested = requested;
                    total_demand += requested;
                }
            }

            if let Some(producer) = module.as_producer() {
                let available = producer.available(&module_ctx, resource);
                if available > 0.0 {
                    let priority = producer.production_priority(&module_ctx);
                    supplies.push(Throughput {
                        index: i,
                        priority,
                        amount: available,
                    });
                    let entry = modules.entry(i).or_default();
                    entry.production_priority = Some(priority);
                    entry.available = available;
                    total_available += available;
                }
            }

            if let Some(storage) = module.as_storage() {
                let priority = storage.storage_priority(&module_ctx);

                let can_charge = storage.requested(&module_ctx, resource);
                if can_charge > 0.0 {
                    charge_slots.push(Throughput {
                        index: i,
                        priority,
                        amount: can_charge,
                    });
                    let entry = modules.entry(i).or_default();
                    entry.storage_priority = Some(priority);
                    entry.storage_requested = can_charge;
                }

                let can_discharge = storage.available(&module_ctx, resource);
                if can_discharge > 0.0 {
                    discharge_slots.push(Throughput {
                        index: i,
                        priority,
                        amount: can_discharge,
                    });
                    let entry = modules.entry(i).or_default();
                    entry.storage_priority = Some(priority);
                    entry.storage_available = can_discharge;
                }
            }
        }

        let has_activity = total_demand > 0.0
            || total_available > 0.0
            || !charge_slots.is_empty()
            || !discharge_slots.is_empty();

        if !has_activity {
            return None;
        }

        supplies.sort_unstable_by(|a, b| b.priority.cmp(&a.priority));
        demands.sort_unstable_by(|a, b| b.priority.cmp(&a.priority));
        let total_charge_capacity: f32 = charge_slots.iter().map(|s| s.amount).sum();

        let produced = self.produce_by_tier(
            &module_ctx,
            resource,
            &supplies,
            &mut modules,
            total_demand + total_charge_capacity,
        );
        let consumed =
            self.consume_by_tier(&module_ctx, resource, &demands, &mut modules, produced);

        let surplus = produced - consumed;
        let mut total_charged = 0.0;
        if surplus > 0.0 {
            charge_slots.sort_unstable_by(|a, b| b.priority.cmp(&a.priority));
            total_charged =
                self.charge_storage(&module_ctx, resource, &charge_slots, &mut modules, surplus);
        }

        let deficit = total_demand - consumed;
        let mut total_discharged = 0.0;
        if deficit > 0.0 {
            discharge_slots.sort_unstable_by(|a, b| b.priority.cmp(&a.priority));
            total_discharged = self.discharge_storage(
                &module_ctx,
                resource,
                &discharge_slots,
                &mut modules,
                deficit,
            );

            if total_discharged > 0.0 {
                self.consume_remainder(
                    &module_ctx,
                    resource,
                    &demands,
                    &mut modules,
                    total_discharged,
                );
            }
        }

        let rate = 1.0 / ctx.delta;
        for stat in modules.values_mut() {
            stat.requested *= rate;
            stat.consumed *= rate;
            stat.available *= rate;
            stat.produced *= rate;
            stat.storage_requested *= rate;
            stat.storage_charged *= rate;
            stat.storage_available *= rate;
            stat.storage_discharged *= rate;
        }

        Some(GridReport {
            total_demand: total_demand * rate,
            total_available: total_available * rate,
            total_produced: produced * rate,
            total_charged: total_charged * rate,
            total_discharged: total_discharged * rate,
            modules,
        })
    }

    fn produce_by_tier(
        &mut self,
        ctx: &crate::state::ship::module::ModuleContext,
        resource: Resource,
        supplies: &[Throughput],
        modules: &mut HashMap<usize, ModuleReport>,
        total_demand: f32,
    ) -> f32 {
        let mut produced = 0.0;
        let mut i = 0;

        while i < supplies.len() && produced < total_demand {
            let tier_priority = supplies[i].priority;

            let tier_start = i;
            let mut tier_available = 0.0;
            while i < supplies.len() && supplies[i].priority == tier_priority {
                tier_available += supplies[i].amount;
                i += 1;
            }

            let needed = total_demand - produced;
            let ratio = if needed >= tier_available {
                1.0
            } else {
                needed / tier_available
            };

            for supply in &supplies[tier_start..i] {
                let to_take = supply.amount * ratio;
                if let Some(producer) = self.modules[supply.index].as_producer_mut() {
                    producer.take(ctx, resource, to_take);
                }
                modules.entry(supply.index).or_default().produced = to_take;
                produced += to_take;
            }
        }

        produced
    }

    fn consume_by_tier(
        &mut self,
        ctx: &crate::state::ship::module::ModuleContext,
        resource: Resource,
        demands: &[Throughput],
        modules: &mut HashMap<usize, ModuleReport>,
        mut remaining: f32,
    ) -> f32 {
        let mut total_consumed = 0.0;
        let mut i = 0;

        while i < demands.len() && remaining > 0.0 {
            let tier_priority = demands[i].priority;

            let tier_start = i;
            let mut tier_demand = 0.0;
            while i < demands.len() && demands[i].priority == tier_priority {
                tier_demand += demands[i].amount;
                i += 1;
            }

            let ratio = if remaining >= tier_demand {
                1.0
            } else {
                remaining / tier_demand
            };

            for demand in &demands[tier_start..i] {
                let to_give = demand.amount * ratio;
                if let Some(consumer) = self.modules[demand.index].as_consumer_mut() {
                    consumer.receive(ctx, resource, to_give);
                }
                modules.entry(demand.index).or_default().consumed = to_give;
                remaining -= to_give;
                total_consumed += to_give;
            }
        }

        total_consumed
    }

    fn consume_remainder(
        &mut self,
        ctx: &crate::state::ship::module::ModuleContext,
        resource: Resource,
        demands: &[Throughput],
        modules: &mut HashMap<usize, ModuleReport>,
        mut remaining: f32,
    ) {
        let mut i = 0;

        while i < demands.len() && remaining > 0.0 {
            let tier_priority = demands[i].priority;

            let tier_start = i;
            let mut tier_unsatisfied = 0.0;
            while i < demands.len() && demands[i].priority == tier_priority {
                let already = modules.get(&demands[i].index).map_or(0.0, |m| m.consumed);
                tier_unsatisfied += demands[i].amount - already;
                i += 1;
            }

            if tier_unsatisfied <= 0.0 {
                continue;
            }

            let ratio = if remaining >= tier_unsatisfied {
                1.0
            } else {
                remaining / tier_unsatisfied
            };

            for demand in &demands[tier_start..i] {
                let already = modules.get(&demand.index).map_or(0.0, |m| m.consumed);
                let shortfall = demand.amount - already;
                if shortfall <= 0.0 {
                    continue;
                }

                let to_give = shortfall * ratio;
                if let Some(consumer) = self.modules[demand.index].as_consumer_mut() {
                    consumer.receive(ctx, resource, to_give);
                }
                let entry = modules.entry(demand.index).or_default();
                entry.consumed += to_give;
                remaining -= to_give;
            }
        }
    }

    fn charge_storage(
        &mut self,
        ctx: &crate::state::ship::module::ModuleContext,
        resource: Resource,
        slots: &[Throughput],
        modules: &mut HashMap<usize, ModuleReport>,
        mut remaining: f32,
    ) -> f32 {
        let mut total_charged = 0.0;
        let mut i = 0;

        while i < slots.len() && remaining > 0.0 {
            let tier_priority = slots[i].priority;

            let tier_start = i;
            let mut tier_capacity = 0.0;
            while i < slots.len() && slots[i].priority == tier_priority {
                tier_capacity += slots[i].amount;
                i += 1;
            }

            let ratio = if remaining >= tier_capacity {
                1.0
            } else {
                remaining / tier_capacity
            };

            for slot in &slots[tier_start..i] {
                let to_charge = slot.amount * ratio;
                if let Some(storage) = self.modules[slot.index].as_storage_mut() {
                    storage.receive(ctx, resource, to_charge);
                }
                modules.entry(slot.index).or_default().storage_charged = to_charge;
                remaining -= to_charge;
                total_charged += to_charge;
            }
        }

        total_charged
    }

    fn discharge_storage(
        &mut self,
        ctx: &crate::state::ship::module::ModuleContext,
        resource: Resource,
        slots: &[Throughput],
        modules: &mut HashMap<usize, ModuleReport>,
        mut remaining: f32,
    ) -> f32 {
        let mut total_discharged = 0.0;
        let mut i = 0;

        while i < slots.len() && remaining > 0.0 {
            let tier_priority = slots[i].priority;

            let tier_start = i;
            let mut tier_available = 0.0;
            while i < slots.len() && slots[i].priority == tier_priority {
                tier_available += slots[i].amount;
                i += 1;
            }

            let ratio = if remaining >= tier_available {
                1.0
            } else {
                remaining / tier_available
            };

            for slot in &slots[tier_start..i] {
                let to_discharge = slot.amount * ratio;
                if let Some(storage) = self.modules[slot.index].as_storage_mut() {
                    storage.take(ctx, resource, to_discharge);
                }
                modules.entry(slot.index).or_default().storage_discharged = to_discharge;
                remaining -= to_discharge;
                total_discharged += to_discharge;
            }
        }

        total_discharged
    }
}
