//! Receive Wayland file drops without blocking the window event loop.
mod uri_list;

use std::io::{self, Read};

use sctk::data_device_manager::{
    data_device::{DataDeviceData, DataDeviceHandler},
    data_offer::{DataOfferData, DataOfferHandler, DragOffer},
    DataDeviceManagerState,
};
use sctk::reexports::calloop::PostAction;
use sctk::reexports::client::{
    delegate_dispatch,
    protocol::{
        wl_data_device::WlDataDevice,
        wl_data_device_manager::{DndAction, WlDataDeviceManager},
        wl_data_offer::WlDataOffer,
        wl_surface::WlSurface,
    },
    Connection, QueueHandle,
};

use super::{make_wid, state::WinitState};
use crate::event::WindowEvent;

const MIME: &str = "text/uri-list";
const MAX_BYTES: usize = 1024 * 1024;

impl DataDeviceHandler for WinitState {
    fn enter(&mut self, _: &Connection, _: &QueueHandle<Self>, device: &WlDataDevice, _: f64, _: f64, surface: &WlSurface) {
        let Some(device) = self.data_devices.values().find(|item| item.inner() == device) else { return };
        let Some(offer) = device.data().drag_offer() else { return };
        let supported = self.windows.borrow().contains_key(&make_wid(surface))
            && offer.with_mime_types(|types| types.iter().any(|mime| mime == MIME));
        offer.accept_mime_type(offer.serial, supported.then(|| MIME.to_owned()));
        if supported {
            offer.set_actions(DndAction::Copy, DndAction::Copy);
        }
    }

    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice) {}
    fn motion(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice, _: f64, _: f64) {}
    fn selection(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice) {}

    fn drop_performed(&mut self, _: &Connection, _: &QueueHandle<Self>, device: &WlDataDevice) {
        let Some(device) = self.data_devices.values().find(|item| item.inner() == device) else { return };
        let Some(offer) = device.data().drag_offer() else { return };
        if !offer.with_mime_types(|types| types.iter().any(|mime| mime == MIME)) {
            offer.destroy();
            return;
        }
        let window_id = make_wid(&offer.surface);
        let pipe = match offer.receive(MIME.to_owned()) {
            Ok(pipe) => pipe,
            Err(error) => {
                tracing::warn!("Failed to receive file drop: {error}");
                offer.finish();
                offer.destroy();
                return;
            }
        };
        let cleanup = offer.clone();
        let mut bytes = Vec::new();
        let result = self.loop_handle.insert_source(pipe, move |_, file, state| {
            let mut chunk = [0; 8192];
            // SAFETY: the registered file remains owned by calloop and is never closed here.
            let read = unsafe { file.get_mut() }.read(&mut chunk);
            match read {
                Ok(0) => {
                    if state.windows.borrow().contains_key(&window_id) {
                        for path in uri_list::paths(&bytes) {
                            state.events_sink.push_window_event(WindowEvent::DroppedFile(path), window_id);
                        }
                    }
                    offer.finish();
                    offer.destroy();
                    PostAction::Remove
                }
                Ok(n) if bytes.len() + n <= MAX_BYTES => {
                    bytes.extend_from_slice(&chunk[..n]);
                    PostAction::Continue
                }
                Err(error) if matches!(error.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock) => PostAction::Continue,
                _ => {
                    tracing::warn!("Failed to read file drop or size limit exceeded");
                    offer.finish();
                    offer.destroy();
                    PostAction::Remove
                }
            }
        });
        if let Err(error) = result {
            tracing::warn!("Failed to register file drop: {error}");
            cleanup.finish();
            cleanup.destroy();
        }
    }
}

impl DataOfferHandler for WinitState {
    fn source_actions(&mut self, _: &Connection, _: &QueueHandle<Self>, offer: &mut DragOffer, _: DndAction) {
        offer.set_actions(DndAction::Copy, DndAction::Copy);
    }
    fn selected_action(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &mut DragOffer, _: DndAction) {}
}

delegate_dispatch!(WinitState: [WlDataDeviceManager: sctk::globals::GlobalData] => DataDeviceManagerState);
delegate_dispatch!(WinitState: [WlDataOffer: DataOfferData] => DataDeviceManagerState);
delegate_dispatch!(WinitState: [WlDataDevice: DataDeviceData] => DataDeviceManagerState);
