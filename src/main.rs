use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Button, CssProvider, Overlay, gdk::Display};

// Подключаем трейт с методами layer-shell
use gtk4_layer_shell::{LayerShell, Layer, Edge, KeyboardMode};

fn main() {
    let app = Application::builder()
        .application_id("com.example.powermenu")
        .build();

    app.connect_startup(|app| {
        let provider = CssProvider::new();
        provider.load_from_data("
            window {
                background: transparent;
            }
            .backdrop {
                background: rgba(0, 0, 0, 0.45);
                border: none;
                outline: none;
            }
            button.power-btn {
                background: #3b4252;
                border-radius: 60px;
                min-width: 120px;
                min-height: 120px;
                font-size: 40px;
                border: 2px solid #434c5e;
                color: #81a1c1;
            }
            button.power-btn:hover {
                background: #434c5e;
                border-color: #81a1c1;
            }
        ");
        gtk::style_context_add_provider_for_display(
            &Display::default().expect("no display"),
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        build_ui(app);
    });

    app.run();
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .build();

    // Настраиваем Layer Shell
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Bottom, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_exclusive_zone(-1);

    // Overlay позволяет накладывать виджеты друг на друга слоями
    let overlay = Overlay::new();

    // 1. ФОНОВЫЙ СЛОЙ (Невидимая кнопка на весь экран)
    let backdrop = Button::new();
    backdrop.set_css_classes(&["backdrop"]);
    
    // При клике на пустое место (фон) — закрываем приложение
    backdrop.connect_clicked(|_| {
        std::process::exit(0);
    });
    
    // Устанавливаем фон как базовый слой
    overlay.set_child(Some(&backdrop));

    // 2. ОСНОВНОЙ КОНТЕНТ (Кнопка питания)
    let button = Button::builder()
        .label("󰤄")
        .tooltip_text("Suspend")
        .css_classes(["power-btn"])
        // Запрещаем кнопке растягиваться и выравниваем строго по центру
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();

    button.connect_clicked(|_| {
        let _ = std::process::Command::new("systemctl").arg("suspend").status();
    });

    // Кладем кнопку поверх фона
    overlay.add_overlay(&button);

    // Помещаем Overlay в окно
    window.set_child(Some(&overlay));

    // Обработка нажатия Escape
    let key_ctrl = gtk::EventControllerKey::new();
    key_ctrl.connect_key_pressed(|_, key, _, _| {
        if key == gtk::gdk::Key::Escape {
            std::process::exit(0);
        }
        glib::Propagation::Proceed
    });
    window.add_controller(key_ctrl);

    window.present();
}