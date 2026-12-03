use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div,
};

use super::scaffold::Scaffold;

pub struct BootstrapView {
    scaffold: Entity<Scaffold>,
}

impl BootstrapView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        fn fun_name(cx: &mut Context<'_, Scaffold>) -> Scaffold {
            Scaffold::new(cx)
        }
        let scaffold = cx.new(fun_name);
        Self { scaffold }
    }
}

impl Render for BootstrapView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.scaffold.clone())
    }
}
