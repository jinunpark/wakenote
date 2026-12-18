use crate::microphone_level::{
    DeviceVolume, MicrophoneLevelError, MicrophoneVolumeBackend, SystemInputDevice,
};
use wasapi::{DeviceEnumerator, Direction};
use windows::Win32::{Media::Audio::Endpoints::IAudioEndpointVolume, System::Com::CLSCTX_ALL};

#[derive(Default, Clone, Copy, Debug)]
pub struct PlatformVolumeBackend;

type Result<T> = std::result::Result<T, MicrophoneLevelError>;

fn error(e: impl std::fmt::Display) -> MicrophoneLevelError {
    MicrophoneLevelError::Backend(e.to_string())
}

impl PlatformVolumeBackend {
    pub fn new() -> Self {
        Self
    }

    fn volume(uid: &str, set: Option<u8>) -> Result<DeviceVolume> {
        let _com = super::ComApartment::enter().map_err(error)?;
        let device = DeviceEnumerator::new()
            .and_then(|e| e.get_device(uid))
            .map_err(error)?;
        if device.get_direction() != Direction::Capture {
            return Err(MicrophoneLevelError::DeviceUnavailable(uid.into()));
        }
        let endpoint: IAudioEndpointVolume =
            unsafe { device.as_immdevice().Activate(CLSCTX_ALL, None) }.map_err(error)?;
        if let Some(percent) = set {
            unsafe {
                endpoint.SetMasterVolumeLevelScalar(
                    f32::from(percent.min(100)) / 100.,
                    std::ptr::null(),
                )
            }
            .map_err(error)?;
        }
        let scalar = unsafe { endpoint.GetMasterVolumeLevelScalar() }.map_err(error)?;
        Ok(DeviceVolume {
            volume_percent: (scalar * 100.).round() as u8,
            writable: true,
        })
    }
}

impl MicrophoneVolumeBackend for PlatformVolumeBackend {
    fn input_devices(&self) -> Result<Vec<SystemInputDevice>> {
        let _com = super::ComApartment::enter().map_err(error)?;
        let devices = DeviceEnumerator::new()
            .and_then(|e| e.get_device_collection(Direction::Capture))
            .map_err(error)?;
        // CPAL 0.16 also enumerates active capture endpoints in MMDevice order.
        // live_capture matches both the index and the friendly name.
        (0..devices.get_nbr_devices().map_err(error)?)
            .map(|index| {
                let device = devices.get_device_at_index(index).map_err(error)?;
                let label = device.get_friendlyname().map_err(error)?;
                Ok(SystemInputDevice {
                    uid: device.get_id().map_err(error)?,
                    legacy_cpal_id: Some(crate::live_capture::stable_input_device_id(
                        index as usize,
                        &label,
                    )),
                    label,
                })
            })
            .collect()
    }

    fn default_input_uid(&self) -> Result<Option<String>> {
        let _com = super::ComApartment::enter().map_err(error)?;
        DeviceEnumerator::new()
            .and_then(|e| e.get_default_device(Direction::Capture))
            .and_then(|device| device.get_id())
            .map(Some)
            .map_err(error)
    }

    fn read_volume(&self, uid: &str) -> Result<DeviceVolume> {
        Self::volume(uid, None)
    }

    fn write_volume(&self, uid: &str, percent: u8) -> Result<DeviceVolume> {
        Self::volume(uid, Some(percent))
    }
}
