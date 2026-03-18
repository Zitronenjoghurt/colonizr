use colonizr_core::state::ship::module::ShipModule;
use egui::{Id, Response, Ui, Widget, WidgetText};
use std::hash::Hash;

pub struct ModuleSelector<'a> {
    modules: &'a [Box<dyn ShipModule>],
    selected_index: &'a mut Option<usize>,
    id: Id,
    label: WidgetText,
}

impl<'a> ModuleSelector<'a> {
    pub fn new(modules: &'a [Box<dyn ShipModule>], selected_index: &'a mut Option<usize>) -> Self {
        Self {
            modules,
            selected_index,
            id: Id::new("module_selector"),
            label: Default::default(),
        }
    }

    pub fn id(mut self, id: impl Hash) -> Self {
        self.id = Id::new(id);
        self
    }

    pub fn label(mut self, label: impl Into<WidgetText>) -> Self {
        self.label = label.into();
        self
    }
}

impl Widget for ModuleSelector<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let old_value = *self.selected_index;
        let selected_module = self.selected_index.and_then(|i| self.modules.get(i));
        let selected_text = selected_module.map(|m| m.name()).unwrap_or("");

        ui.horizontal(|ui| {
            let mut response = egui::ComboBox::new(self.id, self.label)
                .selected_text(selected_text)
                .show_ui(ui, |ui| {
                    ui.selectable_value(self.selected_index, None, "");
                    for (i, module) in self.modules.iter().enumerate() {
                        ui.selectable_value(self.selected_index, Some(i), module.name());
                    }
                })
                .response;

            if *self.selected_index != old_value {
                response.mark_changed();
            }

            response
        })
        .inner
    }
}
