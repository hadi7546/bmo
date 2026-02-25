use gpui::prelude::FluentBuilder;
use gpui::{Context, Div, InteractiveElement, ParentElement, Render, Styled, div, rgb};
use gpui_component::ActiveTheme as _;

struct TodoItem {
    title: String,
    completed: bool,
}

pub struct TodoList {
    items: Vec<TodoItem>,
}

impl TodoList {
    pub fn new() -> Self {
        return Self {
            items: vec![
                TodoItem {
                    title: "Plan today\'s focus goals".to_string(),
                    completed: false,
                },
                TodoItem {
                    title: "Review completed sessions".to_string(),
                    completed: false,
                },
            ],
        };
    }

    fn toggle_item(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(item) = self.items.get_mut(index) {
            item.completed = !item.completed;
            cx.notify();
        }
    }

    fn add_item(&mut self, cx: &mut Context<Self>) {
        let item_number = self.items.len() + 1;
        self.items.push(TodoItem {
            title: format!("New task #{item_number}"),
            completed: false,
        });

        cx.notify();
    }

    fn list_item(&self, index: usize, item: &TodoItem, cx: &mut Context<Self>) -> Div {
        return div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .border_1()
            .border_color(cx.theme().border)
            .rounded_md()
            .hover(|el| el.bg(rgb(0x141414)))
            .child(
                div()
                    .size_5()
                    .rounded_full()
                    .border_1()
                    .border_color(cx.theme().border)
                    .when(item.completed, |el| el.bg(rgb(0x40A46A))),
            )
            .child(
                div()
                    .child(item.title.clone())
                    .when(item.completed, |el| el.text_color(rgb(0x7F7F7F))),
            )
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(move |this, _e, _w, cx| {
                    this.toggle_item(index, cx);
                }),
            );
    }
}

impl Render for TodoList {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let completed_count = self.items.iter().filter(|item| item.completed).count();

        return div()
            .w_full()
            .p_3()
            .border_1()
            .border_color(cx.theme().border)
            .rounded_xl()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().child("Todo list"))
                    .child(
                        div()
                            .text_sm()
                            .child(format!("{completed_count}/{} done", self.items.len())),
                    ),
            )
            .children(
                self.items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| self.list_item(index, item, cx)),
            )
            .child(
                div()
                    .mt_1()
                    .px_3()
                    .py_2()
                    .text_center()
                    .border_1()
                    .border_color(cx.theme().border)
                    .rounded_md()
                    .hover(|el| el.bg(rgb(0x121212)))
                    .child("+ Add task")
                    .on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _event, _window, cx| {
                            this.add_item(cx);
                        }),
                    ),
            );
    }
}
