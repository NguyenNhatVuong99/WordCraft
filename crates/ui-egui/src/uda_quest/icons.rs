//! Quest outline symbols, on the design system's 24 px grid. No font/emoji dependency.
use egui::{Color32, Painter, Rect, Shape, Stroke, pos2};

#[derive(Clone, Copy)]
pub enum Icon {
    Book,
    Play,
    Pointer,
    Trophy,
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, ink: Color32) {
    let point = |x: f32, y: f32| pos2(rect.left() + x * rect.width() / 24.0, rect.top() + y * rect.height() / 24.0);
    let stroke = Stroke::new(rect.width() / 16.0, ink);
    let path = |points: &[(f32, f32)]| {
        painter.add(Shape::line(points.iter().map(|&(x, y)| point(x, y)).collect(), stroke));
    };
    match icon {
        Icon::Book => {
            path(&[
                (12., 5.),
                (8., 3.),
                (2., 4.),
                (2., 20.),
                (8., 19.),
                (12., 21.),
                (16., 19.),
                (22., 20.),
                (22., 4.),
                (16., 3.),
                (12., 5.),
                (12., 21.),
            ]);
        }
        Icon::Play => {
            painter.circle_stroke(rect.center(), rect.width() * 0.43, stroke);
            path(&[(10., 7.), (17., 12.), (10., 17.), (10., 7.)]);
        }
        Icon::Pointer => {
            path(&[(7., 6.), (21., 12.), (15., 14.), (19., 20.), (16., 22.), (12., 16.), (9., 21.), (7., 6.)]);
            path(&[(3., 3.), (5., 5.)]);
            path(&[(9., 0.), (9., 3.)]);
            path(&[(0., 9.), (3., 9.)]);
        }
        Icon::Trophy => {
            path(&[(6., 3.), (18., 3.), (18., 10.), (16., 14.), (12., 16.), (8., 14.), (6., 10.), (6., 3.)]);
            path(&[(6., 5.), (2., 5.), (2., 10.), (4., 12.), (7., 12.)]);
            path(&[(18., 5.), (22., 5.), (22., 10.), (20., 12.), (17., 12.)]);
            path(&[(12., 16.), (12., 21.)]);
            path(&[(7., 22.), (17., 22.)]);
        }
    }
}
