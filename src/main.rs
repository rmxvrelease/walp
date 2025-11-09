mod create_schedule_page;
mod edit_schedule_page;
mod ext_ops;
mod interval;
mod main_menu;
mod remove_schedule_page;
mod set_schedule_page;
mod ui;
mod utils;

fn main() {
    let menu_selection = main_menu::HomePage::init().unwrap();
    match menu_selection {
        main_menu::MenuSelection::CreateSchedule => {
            create_schedule_page::CSPage::init().unwrap();
        }
        main_menu::MenuSelection::EditSchedule => todo!("edit schedule"),
        main_menu::MenuSelection::RemoveSchedule => todo!("remove schedule"),
        main_menu::MenuSelection::SelectSchedule => todo!("select schedule"),
    };
}
