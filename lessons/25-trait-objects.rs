//! title: Trait objects
//! stage: Advanced
//! react: `Vec<Box<dyn Widget>>` is `children`: a list of different components that can all render.
//! try: Add a `Badge` widget without touching `render_all`.
//! try: Change the parameter to `&[impl Widget]`. Why won't the mixed list fit?
//!
//! Generics pick the function when compiling. `dyn Trait` picks it when running, so one list
//! can hold different types.
//!
//! The cost is a small jump through a table for each call. Use generics by default, and `dyn`
//! when you need a mixed collection or plugins.

trait Widget {
    fn render(&self, depth: usize) -> String;
}

struct Text(String);
struct Button { label: String }
struct Panel { children: Vec<Box<dyn Widget>> }

fn indent(depth: usize) -> String {
    "  ".repeat(depth)
}

impl Widget for Text {
    fn render(&self, depth: usize) -> String { format!("{}{}\n", indent(depth), self.0) }
}
impl Widget for Button {
    fn render(&self, depth: usize) -> String { format!("{}[ {} ]\n", indent(depth), self.label) }
}
impl Widget for Panel {
    fn render(&self, depth: usize) -> String {
        let inside: String = self.children.iter().map(|c| c.render(depth + 1)).collect();
        format!("{0}<Panel>\n{inside}{0}</Panel>\n", indent(depth))
    }
}

fn render_all(widgets: &[Box<dyn Widget>]) {
    for widget in widgets {
        print!("{}", widget.render(0));
    }
}

fn main() {
    render_all(&[
        Box::new(Text("Welcome".into())),
        Box::new(Panel {
            children: vec![
                Box::new(Text("Ready?".into())),
                Box::new(Button { label: "Start".into() }),
            ],
        }),
    ]);
}
