//! GTK4/Libadwaita main window for Noble.

use std::cell::RefCell;
use std::rc::Rc;

use chrono::{Datelike, Local};
use gtk4::{gdk, glib, prelude::*};
use libadwaita as adw;
use noble_core::{
    DateFormat, EthiopianDate, EthiopianMonth, GregorianDate, Locale, NumeralSystem, Weekday,
    holidays::{fasting_on_date, holidays_in_year, holidays_on_date},
    localization::{format_ethiopian_date, format_gregorian_date, month_name, weekday_short_name},
    numerals::format_number,
};

type RenderSlot = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

struct CalendarState {
    today: EthiopianDate,
    selected: EthiopianDate,
    view_year: i32,
    view_month: u8,
    locale: Locale,
    numerals: NumeralSystem,
    pin_window: bool,
}

impl CalendarState {
    fn new() -> Self {
        let now = Local::now();
        let greg = GregorianDate::new(now.year(), now.month() as u8, now.day() as u8)
            .expect("valid local date");
        let today = greg.to_ethiopian().expect("supported Ethiopian year");
        let locale = std::env::var("NOBLE_LOCALE")
            .ok()
            .and_then(|v| v.parse::<Locale>().ok())
            .unwrap_or(Locale::Am);
        let numerals = std::env::var("NOBLE_NUMERALS")
            .ok()
            .and_then(|v| v.parse::<NumeralSystem>().ok())
            .unwrap_or(NumeralSystem::Geez);
        Self {
            today,
            selected: today,
            view_year: today.year(),
            view_month: today.month_number(),
            locale,
            numerals,
            pin_window: false,
        }
    }

    fn prev_month(&mut self) {
        if self.view_month == 1 {
            if self.view_year > 1 {
                self.view_year -= 1;
                self.view_month = 13;
            }
        } else {
            self.view_month -= 1;
        }
    }

    fn next_month(&mut self) {
        if self.view_month == 13 {
            self.view_year += 1;
            self.view_month = 1;
        } else {
            self.view_month += 1;
        }
    }

    fn go_today(&mut self) {
        self.view_year = self.today.year();
        self.view_month = self.today.month_number();
        self.selected = self.today;
    }
}

pub fn build_ui(app: &adw::Application) {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let state = Rc::new(RefCell::new(CalendarState::new()));

    let header = adw::HeaderBar::new();
    let prev_btn = gtk4::Button::from_icon_name("go-previous-symbolic");
    let next_btn = gtk4::Button::from_icon_name("go-next-symbolic");
    let today_btn = gtk4::Button::with_label("ዛሬ");
    let numerals_btn = gtk4::Button::with_label("123");
    numerals_btn.set_tooltip_text(Some("Switch between Ge'ez and Arabic numerals"));
    let locale_btn = gtk4::Button::with_label("EN");
    locale_btn.set_tooltip_text(Some("Switch between Amharic and English"));
    let pin_btn = gtk4::ToggleButton::new();
    pin_btn.set_icon_name("view-pin-symbolic");
    pin_btn.set_tooltip_text(Some("Keep window open on focus loss"));

    let month_title = gtk4::Label::new(None);
    month_title.add_css_class("title-4");

    header.pack_start(&prev_btn);
    header.pack_start(&today_btn);
    header.pack_start(&next_btn);
    header.set_title_widget(Some(&month_title));
    header.pack_end(&pin_btn);
    header.pack_end(&locale_btn);
    header.pack_end(&numerals_btn);

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    root.set_margin_top(10);
    root.set_margin_bottom(12);
    root.set_margin_start(12);
    root.set_margin_end(12);

    let grid = gtk4::Grid::new();
    grid.set_row_spacing(4);
    grid.set_column_spacing(4);
    grid.set_column_homogeneous(true);

    let details_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    let selected_eth_label = gtk4::Label::new(None);
    selected_eth_label.set_halign(gtk4::Align::Start);
    selected_eth_label.add_css_class("heading");

    let selected_greg_label = gtk4::Label::new(None);
    selected_greg_label.set_halign(gtk4::Align::Start);
    selected_greg_label.add_css_class("dim-label");

    let observance_label = gtk4::Label::new(None);
    observance_label.set_halign(gtk4::Align::Start);
    observance_label.set_wrap(true);

    details_box.append(&selected_eth_label);
    details_box.append(&selected_greg_label);
    details_box.append(&observance_label);

    root.append(&grid);
    root.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
    root.append(&details_box);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&root));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Noble")
        .default_width(420)
        .default_height(500)
        .resizable(false)
        .content(&toolbar_view)
        .build();

    let render: Rc<dyn Fn()> = {
        let state = Rc::clone(&state);
        let grid = grid.clone();
        let month_title = month_title.clone();
        let today_btn = today_btn.clone();
        let numerals_btn = numerals_btn.clone();
        let locale_btn = locale_btn.clone();
        let selected_eth_label = selected_eth_label.clone();
        let selected_greg_label = selected_greg_label.clone();
        let observance_label = observance_label.clone();
        let render_slot: RenderSlot = Rc::new(RefCell::new(None));
        let render_slot_weak = Rc::downgrade(&render_slot);

        let closure: Rc<dyn Fn()> = Rc::new(move || {
            let st = state.borrow();
            let month_enum =
                EthiopianMonth::from_number(st.view_month).expect("valid month 1..=13");
            let year_str =
                format_number(st.view_year as u64, st.numerals).expect("year >= 1");
            month_title.set_text(&format!("{} {year_str}", month_name(month_enum, st.locale)));
            today_btn.set_label(match st.locale {
                Locale::Am => "ዛሬ",
                Locale::En => "Today",
            });
            numerals_btn.set_label(match st.numerals {
                NumeralSystem::Geez => "123",
                NumeralSystem::Arabic => "ግዕዝ",
            });
            locale_btn.set_label(match st.locale {
                Locale::Am => "EN",
                Locale::En => "አማ",
            });

            while let Some(child) = grid.first_child() {
                grid.remove(&child);
            }

            let weekdays = [
                Weekday::Sunday,
                Weekday::Monday,
                Weekday::Tuesday,
                Weekday::Wednesday,
                Weekday::Thursday,
                Weekday::Friday,
                Weekday::Saturday,
            ];
            for (col, wd) in weekdays.iter().enumerate() {
                let lbl = gtk4::Label::new(Some(weekday_short_name(*wd, st.locale)));
                lbl.add_css_class("dim-label");
                grid.attach(&lbl, col as i32, 0, 1, 1);
            }

            let first_day = EthiopianDate::new(st.view_year, st.view_month, 1).expect("valid");
            let start_col = first_day.weekday().sunday_index() as i32;
            let days_in_month =
                EthiopianDate::days_in_month(st.view_year, st.view_month).expect("valid");
            let year_holidays = holidays_in_year(st.view_year, true);

            for d in 1..=days_in_month {
                let date = EthiopianDate::new(st.view_year, st.view_month, d).expect("valid");
                let greg = date.to_gregorian();
                let pos = start_col + i32::from(d - 1);
                let col = pos % 7;
                let row = pos / 7 + 1;

                let cell_box = gtk4::Box::new(gtk4::Orientation::Vertical, 1);
                let eth_txt = format_number(u64::from(d), st.numerals).expect("day >= 1");
                let eth_lbl = gtk4::Label::new(Some(&eth_txt));
                let greg_lbl = gtk4::Label::new(Some(&format!("{}/{}", greg.month(), greg.day())));
                greg_lbl.add_css_class("calendar-day-gregorian");

                cell_box.append(&eth_lbl);
                cell_box.append(&greg_lbl);

                if year_holidays.iter().any(|h| h.date == date) {
                    let dot = gtk4::Label::new(Some("•"));
                    dot.add_css_class("calendar-day-holiday-dot");
                    cell_box.append(&dot);
                }

                let btn = gtk4::Button::builder().child(&cell_box).build();
                btn.add_css_class("flat");
                btn.add_css_class("calendar-day");
                if date == st.today {
                    btn.add_css_class("calendar-day-today");
                }
                if date == st.selected {
                    btn.add_css_class("calendar-day-selected");
                }

                let state_click = Rc::clone(&state);
                let render_weak = render_slot_weak.clone();
                btn.connect_clicked(move |_| {
                    state_click.borrow_mut().selected = date;
                    if let Some(slot) = render_weak.upgrade()
                        && let Some(cb) = slot.borrow().as_ref()
                    {
                        cb();
                    }
                });

                grid.attach(&btn, col, row, 1, 1);
            }

            selected_eth_label.set_text(&format_ethiopian_date(
                st.selected,
                st.locale,
                st.numerals,
                DateFormat::Long,
            ));
            selected_greg_label.set_text(&format_gregorian_date(
                st.selected.to_gregorian(),
                Locale::En,
            ));

            let mut notes = Vec::new();
            for h in holidays_on_date(st.selected, true) {
                notes.push(format!("• {}", h.name(st.locale)));
            }
            for f in fasting_on_date(st.selected) {
                notes.push(format!("• {}", f.name(st.locale)));
            }
            observance_label.set_text(&notes.join("\n"));
        });

        *render_slot.borrow_mut() = Some(Rc::clone(&closure));
        closure
    };

    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render);
        prev_btn.connect_clicked(move |_| {
            state.borrow_mut().prev_month();
            render();
        });
    }
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render);
        next_btn.connect_clicked(move |_| {
            state.borrow_mut().next_month();
            render();
        });
    }
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render);
        today_btn.connect_clicked(move |_| {
            state.borrow_mut().go_today();
            render();
        });
    }
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render);
        numerals_btn.connect_clicked(move |_| {
            {
                let mut st = state.borrow_mut();
                st.numerals = match st.numerals {
                    NumeralSystem::Geez => NumeralSystem::Arabic,
                    NumeralSystem::Arabic => NumeralSystem::Geez,
                };
            }
            render();
        });
    }
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render);
        locale_btn.connect_clicked(move |_| {
            {
                let mut st = state.borrow_mut();
                st.locale = match st.locale {
                    Locale::Am => Locale::En,
                    Locale::En => Locale::Am,
                };
            }
            render();
        });
    }
    {
        let state = Rc::clone(&state);
        pin_btn.connect_toggled(move |btn| {
            state.borrow_mut().pin_window = btn.is_active();
        });
    }

    // Escape key closes compact calendar window
    let key_ctrl = gtk4::EventControllerKey::new();
    {
        let win_weak = window.downgrade();
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape
                && let Some(win) = win_weak.upgrade()
            {
                win.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(key_ctrl);

    // Close on focus loss unless pinned
    {
        let state = Rc::clone(&state);
        window.connect_is_active_notify(move |win| {
            if !win.is_active() && !state.borrow().pin_window {
                win.close();
            }
        });
    }

    render();
    window.present();
}
