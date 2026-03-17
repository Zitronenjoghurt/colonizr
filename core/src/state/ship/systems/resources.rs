use crate::state::ship::{Ship, ShipContext};
use crate::types::resource::Resource;
use std::collections::HashMap;
use strum::IntoEnumIterator;

#[derive(Debug, Default)]
pub struct ResourceReport {
    pub grids: HashMap<Resource, GridStats>,
}

impl ResourceReport {
    pub fn clear(&mut self) {
        self.grids.clear();
    }
}

#[derive(Debug, Default)]
pub struct GridStats {
    pub total_demand: f32,
    pub total_available: f32,
    pub total_produced: f32,
    pub modules: Vec<ModuleStat>,
}

#[derive(Debug, Default)]
pub struct ModuleStat {
    pub index: usize,
    pub consumption_priority: Option<i32>,
    pub production_priority: Option<i32>,
    pub requested: f32,
    pub consumed: f32,
    pub available: f32,
    pub produced: f32,
}

struct ThroughPut {
    pub index: usize,
    pub priority: i32,
    pub amount: f32,
}

impl Ship {
    pub fn manage_resources(&mut self, ctx: &ShipContext) {
        self.resource_report.clear();
        for resource in Resource::iter() {
            let stats = self.manage_resource(ctx, resource);
            if stats.total_demand > 0.0 || stats.total_available > 0.0 {
                self.resource_report.grids.insert(resource, stats);
            }
        }
    }

    fn manage_resource(&mut self, ctx: &ShipContext, resource: Resource) -> GridStats {
        let module_ctx = ctx.module_context();
        let mut consumers: Vec<ThroughPut> = Vec::new();
        let mut producers: Vec<ThroughPut> = Vec::new();

        let mut total_demand = 0.0;
        let mut total_available = 0.0;

        let mut module_stats: Vec<ModuleStat> = (0..self.modules.len())
            .map(|i| ModuleStat {
                index: i,
                ..Default::default()
            })
            .collect();

        for (i, module) in self.modules.iter().enumerate() {
            if let Some(consumer) = module.as_consumer() {
                let requested = consumer.requested(&module_ctx, resource);
                if requested > 0.0 {
                    let priority = consumer.consumption_priority(&module_ctx);
                    consumers.push(ThroughPut {
                        index: i,
                        priority,
                        amount: requested,
                    });

                    module_stats[i].consumption_priority = Some(priority);
                    module_stats[i].requested = requested;
                    total_demand += requested;
                }
            }

            if let Some(producer) = module.as_producer() {
                let available = producer.available(&module_ctx, resource);
                if available > 0.0 {
                    let priority = producer.production_priority(&module_ctx);
                    producers.push(ThroughPut {
                        index: i,
                        priority,
                        amount: available,
                    });

                    module_stats[i].production_priority = Some(priority);
                    module_stats[i].available = available;
                    total_available += available;
                }
            }
        }

        if total_demand <= 0.0 && total_available <= 0.0 {
            return GridStats::default();
        }

        consumers.sort_by(|a, b| b.priority.cmp(&a.priority));
        producers.sort_by(|a, b| b.priority.cmp(&a.priority));

        let mut produced = 0.0;
        let mut current_prod_priority = producers.first().map(|p| p.priority).unwrap_or(0);
        let mut prod_tier_start_index = 0;

        while prod_tier_start_index < producers.len() {
            if produced >= total_demand {
                break;
            }

            let mut prod_tier_end_index = prod_tier_start_index;
            let mut tier_available = 0.0;

            while prod_tier_end_index < producers.len()
                && producers[prod_tier_end_index].priority == current_prod_priority
            {
                tier_available += producers[prod_tier_end_index].amount;
                prod_tier_end_index += 1;
            }

            let needed = total_demand - produced;

            let draw_ratio = if needed >= tier_available {
                1.0
            } else {
                needed / tier_available
            };

            for index in prod_tier_start_index..prod_tier_end_index {
                let throughput = &producers[index];
                let to_take = throughput.amount * draw_ratio;

                if let Some(producer) = self.modules[throughput.index].as_producer_mut() {
                    producer.take(&module_ctx, resource, to_take);
                }

                module_stats[throughput.index].produced = to_take;
                produced += to_take;
            }

            prod_tier_start_index = prod_tier_end_index;
            if prod_tier_start_index < producers.len() {
                current_prod_priority = producers[prod_tier_start_index].priority;
            }
        }

        let mut remaining = produced;
        let mut current_priority = consumers.first().map(|c| c.priority).unwrap_or(0);
        let mut tier_start_index = 0;

        while tier_start_index < consumers.len() {
            let mut tier_end_index = tier_start_index;
            let mut tier_demand = 0.0;

            while tier_end_index < consumers.len()
                && consumers[tier_end_index].priority == current_priority
            {
                tier_demand += consumers[tier_end_index].amount;
                tier_end_index += 1;
            }

            if remaining <= 0.0 {
                break;
            }

            let satisfaction_ratio = if remaining >= tier_demand {
                1.0
            } else {
                remaining / tier_demand
            };

            for index in tier_start_index..tier_end_index {
                let throughput = &consumers[index];
                let to_give = throughput.amount * satisfaction_ratio;

                if let Some(consumer) = self.modules[throughput.index].as_consumer_mut() {
                    consumer.receive(&module_ctx, resource, to_give);
                }

                module_stats[throughput.index].consumed = to_give;
                remaining -= to_give;
            }

            tier_start_index = tier_end_index;
            if tier_start_index < consumers.len() {
                current_priority = consumers[tier_start_index].priority;
            }
        }

        let rate = 1.0 / ctx.delta;

        let active_modules: Vec<ModuleStat> = module_stats
            .into_iter()
            .filter(|m| m.requested > 0.0 || m.available > 0.0)
            .map(|mut m| {
                m.requested *= rate;
                m.consumed *= rate;
                m.available *= rate;
                m.produced *= rate;
                m
            })
            .collect();

        GridStats {
            total_demand: total_demand * rate,
            total_available: total_available * rate,
            total_produced: produced * rate,
            modules: active_modules,
        }
    }
}
