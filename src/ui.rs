//! The weather screen, an Apple-Weather-inspired layout: a hero with the current conditions, an
//! hourly strip, a 10-day forecast with range bars, and a grid of detail cards. Authored once and
//! realized natively on every backend; the `nav` in `lib.rs` makes it a sidebar+detail split
//! on desktop and a push-list on mobile with no branching here.

use crate::cities::City;
use crate::icons::{Glyph, weather_icon_decorative_fn, weather_icon_fn};
use crate::res;
use crate::settings;
use crate::weather::{DataSource, DayName, Family, Weather};
use day::prelude::*;

/// Map the condition family to its generated localization constant (compile-checked keys).
fn condition_label(f: Family) -> LocalizedText {
    match f {
        Family::Clear => res::str::cond_clear(),
        Family::PartlyCloudy => res::str::cond_partly_cloudy(),
        Family::Cloudy => res::str::cond_cloudy(),
        Family::Fog => res::str::cond_fog(),
        Family::Drizzle => res::str::cond_drizzle(),
        Family::Rain => res::str::cond_rain(),
        Family::Snow => res::str::cond_snow(),
        Family::Thunder => res::str::cond_thunder(),
    }
}

/// Map a day-row label to its localized constant (today, or a weekday).
fn day_label(name: DayName) -> LocalizedText {
    match name {
        DayName::Today => res::str::weather_today(),
        DayName::Weekday(0) => res::str::day_sun(),
        DayName::Weekday(1) => res::str::day_mon(),
        DayName::Weekday(2) => res::str::day_tue(),
        DayName::Weekday(3) => res::str::day_wed(),
        DayName::Weekday(4) => res::str::day_thu(),
        DayName::Weekday(5) => res::str::day_fri(),
        _ => res::str::day_sat(),
    }
}

// Content sits on a colored sky, so text is light and cards are translucent "frosted" panels.
const TEXT: Color = Color::WHITE;
const TEXT2: Color = Color::rgba(1.0, 1.0, 1.0, 0.72);
const CARD: Color = Color::rgba(1.0, 1.0, 1.0, 0.14);
const RANGE_WARM: Color = Color::hex(0xFFD24A);
const RANGE_COOL: Color = Color::hex(0x8FC7FF);
const PRECIP: Color = Color::hex(0x9FD0FF);

/// Sky gradient per condition & time of day: a deep zenith tone falling to a paler horizon,
/// like the reference weather apps (light text reads well on all of these).
pub fn sky(family: crate::weather::Family, is_day: bool) -> LinearGradient {
    use crate::weather::Family::*;
    let (top, horizon) = match (family, is_day) {
        (Clear, true) => (0x1D5FA8, 0x7FB2E5),
        (Clear, false) => (0x070C22, 0x2C3A66),
        (PartlyCloudy, true) => (0x3A6FA5, 0x8FB7DD),
        (PartlyCloudy, false) => (0x121A35, 0x3A4A73),
        (Cloudy, _) => (0x46586B, 0x78899C),
        (Fog, _) => (0x596672, 0x8C99A6),
        (Drizzle, _) => (0x354555, 0x6A7B8C),
        (Rain, _) => (0x253444, 0x5A6B7C),
        (Snow, _) => (0x51637A, 0x93A2B4),
        (Thunder, _) => (0x14181F, 0x4A5262),
    };
    LinearGradient::vertical(Color::hex(top), Color::hex(horizon))
}

/// A forecast stays mounted during refresh; every reading follows its async data.
pub fn weather_page(place: City, state: crate::Forecast) -> impl Piece {
    let content = column((
        load(state, move |loaded| {
            let weather = Memo::new(move || loaded.get());
            loaded_view(&place, weather)
        })
        .loading(loading_view)
        .failed(|e| failed_view(e.to_string())),
        when(
            move || state.refreshing(),
            || {
                label(res::str::weather_refreshing())
                    .color(TEXT2)
                    .id(day::id!(refreshing))
            },
        ),
        when(
            move || state.has_value() && state.with_error(|e| e.is_some()),
            || {
                label(res::str::weather_refresh_failed())
                    .color(TEXT2)
                    .id(day::id!(refresh_failed))
            },
        ),
    ))
    .align(HAlign::Center)
    .padding(Space::L);
    let sky_fill = move || {
        state.with_value(|w| {
            w.map_or_else(
                || LinearGradient::vertical(Color::hex(0x22304a), Color::hex(0x44546e)),
                |w| sky(w.family, w.is_day),
            )
        })
    };
    scroll(content.padding(move || Insets::top(day::safe_area().top)))
        .grow(Dimension::Both)
        .background(sky_fill)
        .grow(Dimension::Both)
}

fn loaded_view(place: &City, w: Memo<Weather>) -> impl Piece + use<> {
    column((
        hero(place, w),
        hourly_strip(w),
        ten_day(w),
        detail_grid(w),
        footer(w),
    ))
    .spacing(18.0)
    .align(HAlign::Center)
    .grow(Dimension::Width)
}

fn hero(place: &City, w: Memo<Weather>) -> impl Piece + use<> {
    column((
        label(crate::cities::title(place))
            .font(Font::Title)
            .color(TEXT)
            .a11y(|a| a.role(Role::Heading(1)))
            .id(day::id!(hero_city)),
        // The condition label below names what the glyph shows.
        weather_icon_decorative_fn(move || w.with(|w| Glyph::of(w.family, w.is_day)), 104.0),
        label(move || w.with(|w| settings::temp(w.temp)))
            .font(Font::System(80.0))
            .color(TEXT)
            .id(day::id!(hero_temp)),
        label(move || w.with(|w| condition_label(w.family).format()))
            .font(Font::Title3)
            .color(TEXT)
            .id(day::id!(hero_condition)),
        label(move || {
            w.with(|w| {
                res::str::weather_hilo(res::str::WeatherHilo {
                    high: settings::temp_value(w.high),
                    low: settings::temp_value(w.low),
                })
                .format()
            })
        })
        .font(Font::Headline)
        .color(TEXT)
        .a11y(move |a| {
            a.label(move || {
                w.with(|w| {
                    res::str::weather_hilo_spoken(res::str::WeatherHiloSpoken {
                        high: settings::temp_value(w.high),
                        low: settings::temp_value(w.low),
                    })
                    .format()
                })
            })
        })
        .id(day::id!(hero_hilo)),
    ))
    .spacing(6.0)
    .align(HAlign::Center)
    .padding(Space::S)
}

fn section_header(text: LocalizedText) -> impl Piece {
    label(text)
        .font(Font::Caption)
        .color(TEXT2)
        .a11y(|a| a.role(Role::Heading(2)))
}

fn hourly_strip(w: Memo<Weather>) -> impl Piece {
    let cells = each(
        items(
            move || {
                w.with(|w| {
                    w.hourly
                        .iter()
                        .take(8)
                        .cloned()
                        .enumerate()
                        .collect::<Vec<_>>()
                })
            },
            |(index, _)| *index,
        ),
        |slot| {
            column((
                label(move || {
                    slot.with(|(_, h)| {
                        h.hour_label
                            .clone()
                            .unwrap_or_else(|| res::str::weather_now().format())
                    })
                })
                .font(Font::Caption)
                .color(TEXT),
                weather_icon_fn(
                    move || slot.with(|(_, h)| Glyph::of(h.family, h.is_day)),
                    30.0,
                ),
                label(move || slot.with(|(_, h)| settings::temp(h.temp)))
                    .font(Font::Subheadline)
                    .color(TEXT),
            ))
            .spacing(6.0)
            .align(HAlign::Center)
            .grow(Dimension::Width)
        },
    );
    card(
        column((
            section_header(res::str::weather_hourly()),
            row((cells,)).spacing(2.0),
        ))
        .spacing(10.0)
        .align(HAlign::Leading),
    )
    .id(day::id!(hourly))
}

fn ten_day(w: Memo<Weather>) -> impl Piece {
    let rows = each(
        items(
            move || w.with(|w| w.daily.iter().cloned().enumerate().collect::<Vec<_>>()),
            |(index, _)| *index,
        ),
        move |slot| {
            grid_row((
                label(move || slot.with(|(_, d)| day_label(d.name).format()))
                    .font(Font::Body)
                    .color(TEXT),
                weather_icon_fn(move || slot.with(|(_, d)| Glyph::of(d.family, true)), 26.0),
                label(move || {
                    slot.with(|(_, d)| {
                        if d.precip > 0 {
                            res::str::weather_percent(d.precip).format()
                        } else {
                            String::new()
                        }
                    })
                })
                .font(Font::Caption)
                .color(PRECIP)
                .a11y(move |a| {
                    a.label(move || {
                        slot.with(|(_, d)| {
                            if d.precip > 0 {
                                res::str::weather_precip_chance(d.precip).format()
                            } else {
                                String::new()
                            }
                        })
                    })
                }),
                label(move || slot.with(|(_, d)| settings::temp(d.low)))
                    .font(Font::Body)
                    .color(TEXT2)
                    .a11y(move |a| {
                        a.label(move || {
                            slot.with(|(_, d)| {
                                res::str::weather_low_temp(settings::temp_value(d.low)).format()
                            })
                        })
                    })
                    .grid_align(Alignment::Trailing),
                range_bar(move || {
                    slot.with(|(_, d)| {
                        w.with(|w| {
                            (
                                d.low,
                                d.high,
                                w.daily.iter().map(|d| d.low).fold(f64::MAX, f64::min),
                                w.daily.iter().map(|d| d.high).fold(f64::MIN, f64::max),
                            )
                        })
                    })
                }),
                label(move || slot.with(|(_, d)| settings::temp(d.high)))
                    .font(Font::Body)
                    .color(TEXT)
                    .a11y(move |a| {
                        a.label(move || {
                            slot.with(|(_, d)| {
                                res::str::weather_high_temp(settings::temp_value(d.high)).format()
                            })
                        })
                    })
                    .grid_align(Alignment::Trailing),
            ))
        },
    );
    card(
        column((
            section_header(res::str::weather_10day()),
            grid((rows,))
                .column_spacing(Space::S)
                .row_spacing(Space::M)
                .align(Alignment::Leading)
                .grow(Dimension::Width),
        ))
        .spacing(10.0)
        .align(HAlign::Leading),
    )
    .id(day::id!(ten_day))
}

/// A temperature range bar: a faint full-width track with a warm-to-cool segment for this day's
/// low→high mapped into the whole week's range (like Apple's forecast bars). A size-aware shape
/// group: the segment positions derive from the laid-out width, in one canvas leaf.
fn range_bar(values: impl Fn() -> (f64, f64, f64, f64) + 'static) -> impl Piece {
    shape_group_fn(move |size| {
        let (low, high, wmin, wmax) = values();
        if size.width <= 0.0 || size.height <= 0.0 {
            return Vec::new();
        }
        let h = 6.0 / size.height;
        let y = 0.5 - h / 2.0;
        let span = (wmax - wmin).max(1.0);
        let x0 = ((low - wmin) / span).clamp(0.0, 1.0);
        let x1 = ((high - wmin) / span).clamp(0.0, 1.0);
        let w = (x1 - x0).max(6.0 / size.width);
        vec![
            rounded_rectangle(3.0)
                .fill(Color::rgba(1.0, 1.0, 1.0, 0.22))
                .at(0.0, y, 1.0, h),
            // Cooler at the low end, warmer at the high end.
            rounded_rectangle(3.0)
                .fill(LinearGradient::horizontal(RANGE_COOL, RANGE_WARM))
                .at(x0, y, w, h),
        ]
    })
    // The low and high labels beside the bar already say the range.
    .a11y(|a| a.decorative())
    .height(22.0)
    .grow(Dimension::Width)
}

fn detail_grid(w: Memo<Weather>) -> impl Piece {
    grid((
        grid_row((
            detail_card(res::str::detail_feels(), move || {
                w.with(|w| settings::temp(w.feels_like))
            }),
            detail_card(res::str::detail_humidity(), move || {
                w.with(|w| res::str::weather_percent(w.humidity).format())
            }),
        )),
        grid_row((
            detail_card(res::str::detail_wind(), move || {
                w.with(|w| res::str::weather_wind(w.wind_kmh.round() as i64).format())
            }),
            detail_card(res::str::detail_uv(), move || {
                w.with(|w| format!("{}", w.uv.round() as i64))
            }),
        )),
        grid_row((
            detail_card(res::str::detail_sunrise(), move || {
                w.with(|w| w.sunrise.clone())
            }),
            detail_card(res::str::detail_sunset(), move || {
                w.with(|w| w.sunset.clone())
            }),
        )),
        detail_card(res::str::detail_pressure(), move || {
            w.with(|w| res::str::weather_pressure(w.pressure.round() as i64).format())
        }),
    ))
    .spacing(Space::M)
    .align(Alignment::TopLeading)
    .grow(Dimension::Width)
}

fn detail_card<M>(title: LocalizedText, value: impl IntoText<M>) -> impl Piece {
    card(
        column((
            label(title).font(Font::Caption).color(TEXT2),
            label(value).font(Font::Title2).color(TEXT),
        ))
        .spacing(Space::S)
        .align(HAlign::Leading),
    )
}

fn footer(w: Memo<Weather>) -> impl Piece {
    column((
        when(
            move || w.with(|w| w.source == DataSource::Mock),
            || {
                label(res::str::data_mock())
                    .font(Font::Caption2)
                    .color(TEXT2)
                    .id(day::id!(data_source))
            },
        ),
        label(res::str::data_attribution())
            .font(Font::Caption2)
            .color(TEXT2),
    ))
    .spacing(2.0)
    .align(HAlign::Center)
    .padding(6.0)
}

/// Wrap content in a translucent rounded card.
fn card(inner: impl Piece) -> impl Piece {
    inner
        .padding(Space::L)
        .background(CARD)
        .corner_radius(18.0)
        .grow(Dimension::Width)
}

fn loading_view() -> impl Piece {
    column((label(res::str::weather_loading())
        .font(Font::Headline)
        .color(TEXT)
        .id(day::id!(loading)),))
    .align(HAlign::Center)
    .padding(40.0)
}

fn failed_view(msg: String) -> impl Piece {
    column((
        label(res::str::weather_error())
            .font(Font::Headline)
            .color(TEXT)
            .id(day::id!(error)),
        label(msg).font(Font::Caption).color(TEXT2),
    ))
    .spacing(Space::S)
    .align(HAlign::Center)
    .padding(40.0)
}
