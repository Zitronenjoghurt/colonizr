use crate::app::widgets::module_detail::ModuleDetail;
use colonizr_core::state::ship::module::ShipModule;
use egui::{Response, ScrollArea, Ui, Widget};

pub struct ModuleList<'a> {
    modules: &'a mut [Box<dyn ShipModule>],
}

impl<'a> ModuleList<'a> {
    pub fn new(modules: &'a mut [Box<dyn ShipModule>]) -> Self {
        Self { modules }
    }
}

impl Widget for ModuleList<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    for (index, module) in self.modules.iter_mut().enumerate() {
                        let header_title = format!("{} ({:?})", module.name(), module.kind());

                        egui::CollapsingHeader::new(header_title)
                            .id_salt(index)
                            .show(ui, |ui| {
                                ui.add(ModuleDetail::new(&mut **module));
                            });

                        ui.separator();
                    }
                })
                .response
            })
            .inner
    }
}
