use crate::app::widgets::module_detail::ModuleDetail;
use colonizr_core::state::ship::module::ShipModule;
use colonizr_core::state::ship::systems::resources::ResourceReport;
use egui::{Response, ScrollArea, Ui, Widget};

pub struct ModuleList<'a> {
    modules: &'a mut [Box<dyn ShipModule>],
    resource_report: &'a ResourceReport,
}

impl<'a> ModuleList<'a> {
    pub fn new(
        modules: &'a mut [Box<dyn ShipModule>],
        resource_report: &'a ResourceReport,
    ) -> Self {
        Self {
            modules,
            resource_report,
        }
    }
}

impl Widget for ModuleList<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    for (index, module) in self.modules.iter_mut().enumerate() {
                        let header_title = format!("{} ({})", module.name(), module.kind());

                        egui::CollapsingHeader::new(header_title)
                            .id_salt(index)
                            .show(ui, |ui| {
                                ui.add(ModuleDetail::new(
                                    &mut **module,
                                    index,
                                    self.resource_report,
                                ));
                            });

                        ui.separator();
                    }
                })
                .response
            })
            .inner
    }
}
