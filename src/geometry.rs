use crate::{Area, Direction, Placement, Rect};

const MINIMUM: Area = Area {
    width: 280.0,
    height: 160.0,
};

pub fn clamp(rect: Rect, area: Area) -> Rect {
    let w = rect.w.max(MINIMUM.width).min(area.width.max(MINIMUM.width));
    let h = rect
        .h
        .max(MINIMUM.height)
        .min(area.height.max(MINIMUM.height));
    Rect {
        w,
        h,
        x: rect.x.max(0.0).min((area.width - w).max(0.0)),
        y: rect.y.max(0.0).min((area.height - h).max(0.0)),
    }
}

pub(crate) fn merge(rect: Rect, change: Placement) -> Rect {
    Rect {
        x: change.x.unwrap_or(rect.x),
        y: change.y.unwrap_or(rect.y),
        w: change.w.unwrap_or(rect.w),
        h: change.h.unwrap_or(rect.h),
    }
}

fn center(rect: Rect) -> (f64, f64) {
    (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
}

pub(crate) fn distance(direction: Direction, from: Rect, to: Rect) -> Option<f64> {
    let (start, end) = (center(from), center(to));
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let ahead = match direction {
        Direction::Left => -dx,
        Direction::Right => dx,
        Direction::Up => -dy,
        Direction::Down => dy,
    };
    (ahead > 0.0).then(|| dx.hypot(dy))
}
