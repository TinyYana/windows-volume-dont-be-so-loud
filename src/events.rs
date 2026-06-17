use std::{ffi::c_void, sync::mpsc::Sender};

use windows::Win32::{
    Foundation::HANDLE,
    Media::Audio::{
        DEVICE_STATE, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
        IMMNotificationClient_Impl, eRender,
    },
    System::Power::{
        DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, HPOWERNOTIFY, PowerRegisterSuspendResumeNotification,
        PowerUnregisterSuspendResumeNotification,
    },
    UI::{
        Shell::PropertiesSystem::PROPERTYKEY,
        WindowsAndMessaging::{
            DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND,
        },
    },
};
use windows_core::{PCWSTR, implement};

#[derive(Clone, Copy, Debug)]
pub(crate) enum AppEvent {
    Startup,
    Poll,
    PowerResume,
    DefaultDeviceChanged,
    DeviceStateChanged,
    /// The UI changed settings or the pause state; re-evaluate immediately.
    SettingsChanged,
    /// Ask the guard loop to exit.
    Shutdown,
}

impl AppEvent {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Startup => "startup",
            Self::Poll => "volume monitor",
            Self::PowerResume => "resume from suspend",
            Self::DefaultDeviceChanged => "default audio device changed",
            Self::DeviceStateChanged => "audio device state changed",
            Self::SettingsChanged => "settings change",
            Self::Shutdown => "shutdown",
        }
    }

    /// Whether this trigger warrants retrying a temporarily unavailable
    /// endpoint (device/power transitions) versus a single best-effort check.
    pub(crate) fn wants_retries(self) -> bool {
        matches!(
            self,
            Self::Startup
                | Self::PowerResume
                | Self::DefaultDeviceChanged
                | Self::DeviceStateChanged
        )
    }
}

pub(crate) struct EndpointNotificationRegistration {
    enumerator: IMMDeviceEnumerator,
    callback: IMMNotificationClient,
}

impl EndpointNotificationRegistration {
    pub(crate) fn new(
        enumerator: IMMDeviceEnumerator,
        events: Sender<AppEvent>,
    ) -> windows_core::Result<Self> {
        let callback: IMMNotificationClient = EndpointNotificationClient { events }.into();

        unsafe {
            enumerator.RegisterEndpointNotificationCallback(&callback)?;
        }

        Ok(Self {
            enumerator,
            callback,
        })
    }
}

impl Drop for EndpointNotificationRegistration {
    fn drop(&mut self) {
        unsafe {
            let _ = self
                .enumerator
                .UnregisterEndpointNotificationCallback(&self.callback);
        }
    }
}

#[implement(IMMNotificationClient)]
struct EndpointNotificationClient {
    events: Sender<AppEvent>,
}

#[allow(non_snake_case)]
impl IMMNotificationClient_Impl for EndpointNotificationClient_Impl {
    fn OnDeviceStateChanged(
        &self,
        _device_id: &PCWSTR,
        _new_state: DEVICE_STATE,
    ) -> windows_core::Result<()> {
        let _ = self.events.send(AppEvent::DeviceStateChanged);
        Ok(())
    }

    fn OnDeviceAdded(&self, _device_id: &PCWSTR) -> windows_core::Result<()> {
        Ok(())
    }

    fn OnDeviceRemoved(&self, _device_id: &PCWSTR) -> windows_core::Result<()> {
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        _role: ERole,
        _default_device_id: &PCWSTR,
    ) -> windows_core::Result<()> {
        if flow == eRender {
            let _ = self.events.send(AppEvent::DefaultDeviceChanged);
        }

        Ok(())
    }

    fn OnPropertyValueChanged(
        &self,
        _device_id: &PCWSTR,
        _key: &PROPERTYKEY,
    ) -> windows_core::Result<()> {
        Ok(())
    }
}

pub(crate) struct PowerNotificationRegistration {
    handle: HPOWERNOTIFY,
    _context: Box<Sender<AppEvent>>,
}

impl PowerNotificationRegistration {
    pub(crate) fn new(events: Sender<AppEvent>) -> windows_core::Result<Self> {
        let mut context = Box::new(events);
        let mut params = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
            Callback: Some(power_notification_callback),
            Context: (&mut *context as *mut Sender<AppEvent>).cast::<c_void>(),
        };
        let mut raw_handle = std::ptr::null_mut::<c_void>();
        let recipient =
            HANDLE((&mut params as *mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS).cast::<c_void>());

        unsafe {
            PowerRegisterSuspendResumeNotification(
                DEVICE_NOTIFY_CALLBACK,
                recipient,
                &mut raw_handle,
            )
            .ok()?;
        }

        Ok(Self {
            handle: HPOWERNOTIFY(raw_handle as isize),
            _context: context,
        })
    }
}

impl Drop for PowerNotificationRegistration {
    fn drop(&mut self) {
        unsafe {
            let _ = PowerUnregisterSuspendResumeNotification(self.handle);
        }
    }
}

unsafe extern "system" fn power_notification_callback(
    context: *const c_void,
    event_type: u32,
    _setting: *const c_void,
) -> u32 {
    if context.is_null() {
        return 0;
    }

    if event_type == PBT_APMRESUMEAUTOMATIC || event_type == PBT_APMRESUMESUSPEND {
        let sender = unsafe { &*(context as *const Sender<AppEvent>) };
        let _ = sender.send(AppEvent::PowerResume);
    }

    0
}
