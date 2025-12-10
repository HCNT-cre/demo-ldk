// ======================================
// Application State
// ======================================

use crate::lightning::LightningEngine;
use crate::models::User;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub users: Arc<Mutex<HashMap<Uuid, User>>>,
    pub lightning: Arc<dyn LightningEngine>,
}

impl AppState {
    pub fn new(lightning: Arc<dyn LightningEngine>) -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::new())),
            lightning,
        }
    }
}

