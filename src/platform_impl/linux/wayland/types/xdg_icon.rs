//! Support for the staging xdg-toplevel-icon protocol.
use sctk::globals::GlobalData;
use sctk::reexports::client::{
    delegate_dispatch,
    globals::{BindError, GlobalList},
    Connection, Dispatch, Proxy, QueueHandle,
};
use wayland_protocols::xdg::toplevel_icon::v1::client::{
    xdg_toplevel_icon_manager_v1::XdgToplevelIconManagerV1, xdg_toplevel_icon_v1::XdgToplevelIconV1,
};

use crate::platform_impl::wayland::state::WinitState;

pub struct IconManager(pub XdgToplevelIconManagerV1);

impl IconManager {
    pub fn bind(globals: &GlobalList, queue: &QueueHandle<WinitState>) -> Result<Self, BindError> {
        globals.bind(queue, 1..=1, GlobalData).map(Self)
    }
}

impl Dispatch<XdgToplevelIconManagerV1, GlobalData, WinitState> for IconManager {
    fn event(
        _: &mut WinitState,
        _: &XdgToplevelIconManagerV1,
        _: <XdgToplevelIconManagerV1 as Proxy>::Event,
        _: &GlobalData,
        _: &Connection,
        _: &QueueHandle<WinitState>,
    ) {
    }
}

impl Dispatch<XdgToplevelIconV1, GlobalData, WinitState> for IconManager {
    fn event(
        _: &mut WinitState,
        _: &XdgToplevelIconV1,
        _: <XdgToplevelIconV1 as Proxy>::Event,
        _: &GlobalData,
        _: &Connection,
        _: &QueueHandle<WinitState>,
    ) {
    }
}

delegate_dispatch!(WinitState: [XdgToplevelIconManagerV1: GlobalData] => IconManager);
delegate_dispatch!(WinitState: [XdgToplevelIconV1: GlobalData] => IconManager);
