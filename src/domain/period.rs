#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Period {
    Morning,
    Noon,
    Afternoon,
    Evening,
}

impl Period {
    pub fn label(self) -> &'static str {
        match self {
            Period::Morning => "Buổi sáng",
            Period::Noon => "Buổi trưa",
            Period::Afternoon => "Buổi chiều",
            Period::Evening => "Buổi tối",
        }
    }
}
