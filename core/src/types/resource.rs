use strum_macros::EnumIter;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, EnumIter)]
pub enum Resource {
    Energy,
}
