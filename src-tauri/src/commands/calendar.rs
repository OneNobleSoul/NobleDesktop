//! Calendars. The links stay in the backend.

use noble_core::calendar::{Appointment, CalendarAdded, CalendarChange, CalendarDraft, CalendarInfo};
use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_hub};
use crate::calendar;
use crate::error::Result;

#[tauri::command]
pub async fn calendar_list(app: AppHandle) -> Result<Vec<CalendarInfo>> {
    Ok(calendar::list(&app))
}

#[tauri::command]
pub async fn calendar_add(app: AppHandle, window: WebviewWindow, draft: CalendarDraft) -> Result<CalendarAdded> {
    only_hub(&window)?;
    blocking(move || calendar::add(&app, draft)).await
}

#[tauri::command]
pub async fn calendar_update(app: AppHandle, window: WebviewWindow, id: String, change: CalendarChange) -> Result<CalendarAdded> {
    only_hub(&window)?;
    blocking(move || calendar::update(&app, &id, change)).await
}

#[tauri::command]
pub async fn calendar_remove(app: AppHandle, window: WebviewWindow, id: String) -> Result<()> {
    only_hub(&window)?;
    blocking(move || calendar::remove(&app, &id)).await
}

#[tauri::command]
pub async fn calendar_refresh(app: AppHandle, id: Option<String>) -> Result<Vec<CalendarInfo>> {
    blocking(move || calendar::refresh(&app, id.as_deref())).await
}

#[tauri::command]
pub async fn calendar_events(app: AppHandle, from: String, to: String) -> Result<Vec<Appointment>> {
    blocking(move || calendar::events(&app, &from, &to)).await
}

#[tauri::command]
pub async fn appointment_join(app: AppHandle, id: String) -> Result<()> {
    blocking(move || calendar::join(&app, &id)).await
}
