use eframe::egui;

struct MyApp {
    pounds_input: String,
    kg_input: String,

    weight_input: String,
    count_input: String,

    fat_input : String,
    height_input: String,
    age_input: String,
    sex_input: String,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            pounds_input: String::new(),
            kg_input: String::new(),

            weight_input: String::new(),
            count_input: String::new(),

            fat_input: String::new(),
            height_input: String::new(),
            age_input: String::new(),
            sex_input: String::new(),
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {

            //конвентер

            ui.heading("Конвертер\n");

            ui.horizontal(|ui| {
                ui.label("Фунты: ");
                ui.text_edit_singleline(&mut self.pounds_input);
            });

            let trimmed1 = self.pounds_input.trim();

            if trimmed1.is_empty() {
                ui.label("Введите вес в фунтах\n");
            } else {
                match trimmed1.parse::<f64>() {
                    Ok(pounds) => {
                        let kg = pounds * 0.45359237;
                        ui.label(format!("= {:.2} килограмм\n", kg));
                    }
                    Err(_) => {
                        ui.colored_label(egui::Color32::RED, "Не похоже на число\n");
                    }
                }
            }

            ui.horizontal(|ui| {
                ui.label("килограммы: ");
                ui.text_edit_singleline(&mut self.kg_input);
            });

            let trimmed1_1 = self.kg_input.trim();

            if trimmed1_1.is_empty() {
                ui.label("Введите вес в килограммах\n");
            } else {
                match trimmed1_1.parse::<f64>() {
                    Ok(KG) => {
                        let pounds = KG / 0.45359237;
                        ui.label(format!("= {:.2} фунтов\n", pounds));
                    }
                    Err(_) => {
                        ui.colored_label(egui::Color32::RED, "Не похоже на число\n");
                    }
                }
            }

            ui.separator();

            //калькулятор 1ПМ

            ui.heading("Калькулятор разового максимума\n");

            ui.horizontal(|ui| {
                ui.label("вес: ");
                ui.text_edit_singleline(&mut self.weight_input);
            });

            ui.horizontal(|ui| {
                ui.label("количество повторений: ");
                ui.text_edit_singleline(&mut self.count_input);
            });

            let trimmed2 = self.weight_input.trim();
            let trimmed3 = self.count_input.trim();

            let mut weight = 0.0;
            let mut count = 0.0;

            if trimmed2.is_empty() && trimmed3.is_empty() {
                ui.label("введите вес и повторения в подходе\n");
            } else if trimmed2.is_empty() {
                ui.label("введите вес\n");
            } else if trimmed3.is_empty() {
                ui.label("введите повторения\n");
            } else {
                match trimmed2.parse::<f64>() {
                    Ok(a) => {
                        weight = a;
                    }
                    Err(_) => {
                        ui.colored_label(egui::Color32::RED, "Не похоже на число");
                    }
                }
                match trimmed3.parse::<f64>() {
                    Ok(b) => {
                        count = b;
                    }
                    Err(_) => {
                        ui.colored_label(egui::Color32::RED, "Не похоже на число");
                    }
                }
                if count > 10.0{
                    ui.label("пожалуйста введите количество повторений до 10\n\
                    иначе формула не сработает\n");
                } else {
                    ui.label(format!("ваш разовый максимум = {:.2}\n", weight/(1.0278-0.0278*count)));
                }
            }
            ui.separator();

            //BMR

            ui.heading("Коэффициент BMR\n");

            ui.horizontal(|ui| {
                ui.label("Ваш вес: ");
                ui.text_edit_singleline(&mut self.fat_input);
            });
            ui.horizontal(|ui| {
                ui.label("Ваш рост: ");
                ui.text_edit_singleline(&mut self.height_input);
            });
            ui.horizontal(|ui| {
                ui.label("Ваш возраст: ");
                ui.text_edit_singleline(&mut self.age_input);
            });
            ui.horizontal(|ui| {
                ui.label("Ваш пол (м/ж): ");
                ui.text_edit_singleline(&mut self.sex_input);
            });

            let trimmed_f = self.fat_input.trim();
            let trimmed_h = self.height_input.trim();
            let trimmed_a = self.age_input.trim();
            let trimmed_s = self.sex_input.trim();

            let mut f = 0.0;
            let mut h = 0.0;
            let mut a = 0.0;

            if trimmed_f.is_empty() || trimmed_h.is_empty() || trimmed_a.is_empty() || trimmed_s.is_empty() {
                ui.label("Введите данные\n");
            } else {
                match trimmed_f.parse::<f64>() {
                    Ok(f_f) => {
                        f = f_f;
                    }
                    Err(_) => {
                        ui.colored_label(egui::Color32::RED, "Не похоже на число");
                    }
                }
                match trimmed_h.parse::<f64>() {
                    Ok(h_h) => {
                        h = h_h;
                    }
                    Err(_) => {
                        ui.colored_label(egui::Color32::RED, "Не похоже на число");
                    }
                }
                match trimmed_a.parse::<f64>() {
                    Ok(a_a) => {
                        a = a_a;
                    }
                    Err(_) => {
                        ui.colored_label(egui::Color32::RED, "Не похоже на число");
                    }
                }
                match trimmed_s {
                    "м" => {
                        ui.label(format!("BMR: {:.2}\nМалоактивный: {:.2}\nСредняя активность: {:.2}\nВысокая активность: {:.2}",10.0*f + 6.25*h - 5.0*a +5.0,
                                         (10.0*f + 6.25*h - 5.0*a +5.0)*1.35, (10.0*f + 6.25*h - 5.0*a +5.0)*1.55,(10.0*f + 6.25*h - 5.0*a +5.0)*1.8 ));
                    }
                    "ж" => {
                        ui.label(format!("BMR: {:.2}\nМалоактивная: {:.2}\nСредняя активность: {:.2}\nВысокая активность: {:.2}",10.0*f + 6.25*h - 5.0*a -161.0,
                                         (10.0*f + 6.25*h - 5.0*a +5.0)*1.35, (10.0*f + 6.25*h - 5.0*a +5.0)*1.55,(10.0*f + 6.25*h - 5.0*a +5.0)*1.8 ));
                    }
                    _ => {
                        ui.label("введите данные\n");
                    }
                }
            }

            ui.separator();
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    eframe::run_native(
        "самое лучшее спортивное приложение бля буду",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}