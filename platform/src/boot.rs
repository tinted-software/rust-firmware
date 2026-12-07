//! The boot-device selection for the QEMU virt platform.
//!
//! BDS takes the removable-media fallback path, `\EFI\BOOT\BOOTAA64.EFI`, on each
//! volume the storage component published, in the order the handle database
//! lists them, and starts the first that loads. The image is loaded by device
//! path rather than from a buffer, so Patina's `LoadImage` reads the file
//! through the volume's Simple File System and records the volume as the
//! image's `DeviceHandle` - which is how a boot loader finds the disk it came
//! from. There are no variable services yet, so there is no `BootOrder` to
//! honour.

use core::{ffi::c_void, ptr::NonNull};

use patina::component::{
    component,
    params::Handle,
    service::{
        Service,
        uefi_services::protocol::{ProtocolPtr, ProtocolServices},
    },
};
use patina::error::{EfiError, Result};
use patina::pi::protocol::bds::{BdsProtocol, PROTOCOL_GUID};
use patina::standard::efi::{self, Guid};
use patina::uefi::boot_services::{
    BootServices, StandardBootServices, protocol_handler::HandleSearchType,
};

/// The removable-media fallback every bootable ESP carries.
const FALLBACK_PATH: &str = "\\EFI\\BOOT\\BOOTAA64.EFI";

static LOADED_IMAGE_GUID: Guid = efi::protocols::loaded_image::PROTOCOL_GUID;
static SIMPLE_FILE_SYSTEM_GUID: Guid = efi::protocols::simple_file_system::PROTOCOL_GUID;
static DEVICE_PATH_GUID: Guid = efi::protocols::device_path::PROTOCOL_GUID;
/// Arguments for q1n1's XNU handoff. Non-q1n1 EFI applications ignore them.
static Q1N1_OPTIONS: [u16; 6] = [
    '-' as u16, '-' as u16, 'x' as u16, 'n' as u16, 'u' as u16, 0,
];

static BDS: BdsProtocol = BdsProtocol { entry: boot };

extern "efiapi" fn boot(_this: *mut BdsProtocol) {
    log::info!("BDS: beginning boot selection");
    let raw_bs = crate::tables::boot_services();
    if raw_bs.is_null() {
        log::error!("BDS: Boot Services were not captured during dispatch");
        park();
    }
    let boot_services = StandardBootServices::new(raw_bs);

    // The DXE core's image is the parent of what BDS loads.
    let parent = match boot_services
        .locate_handle_buffer(HandleSearchType::ByProtocol(&LOADED_IMAGE_GUID))
    {
        Ok(handles) if !handles.is_empty() => handles[0],
        _ => {
            log::error!("BDS: no loaded-image parent handle");
            park();
        }
    };
    let volumes = match boot_services
        .locate_handle_buffer(HandleSearchType::ByProtocol(&SIMPLE_FILE_SYSTEM_GUID))
    {
        Ok(volumes) => volumes,
        Err(_) => {
            log::info!("BDS: no file system to boot from; halting");
            park();
        }
    };

    for &volume in volumes.iter() {
        // SAFETY: the handle came from the handle database, and the device path
        // interface is a well-formed path the storage component installed.
        let path =
            match unsafe { boot_services.handle_protocol_unchecked(volume, &DEVICE_PATH_GUID) } {
                Ok(path) => unsafe {
                    crate::storage::device_path::append_file(
                        path as *const efi::protocols::device_path::Protocol,
                        FALLBACK_PATH,
                    )
                },
                Err(_) => continue,
            };
        let path_pointer =
            NonNull::new(path.as_ptr() as *mut efi::protocols::device_path::Protocol);
        let image = match boot_services.load_image(true, parent, path_pointer, None) {
            Ok(image) => image,
            Err(status) => {
                log::info!("BDS: {FALLBACK_PATH} on volume {volume:p}: {status:?}");
                continue;
            }
        };
        // Pass the explicit XNU boot option. The buffer is static because
        // LoadedImage retains its pointer throughout StartImage.
        match unsafe { boot_services.handle_protocol_unchecked(image, &LOADED_IMAGE_GUID) } {
            Ok(loaded) => {
                let loaded = loaded as *mut efi::protocols::loaded_image::Protocol;
                unsafe {
                    (*loaded).load_options_size =
                        (Q1N1_OPTIONS.len() * core::mem::size_of::<u16>()) as u32;
                    (*loaded).load_options = Q1N1_OPTIONS.as_ptr() as *mut c_void;
                }
            }
            Err(status) => {
                log::error!(
                    "BDS: loaded-image protocol unavailable for the boot image: {status:?}"
                );
                park();
            }
        }
        log::info!("BDS: starting {FALLBACK_PATH} from volume {volume:p}");
        match boot_services.start_image(image) {
            Ok(()) => log::info!("BDS: the boot image returned successfully"),
            Err((status, _exit_data)) => log::error!("BDS: the boot image returned {status:?}"),
        }
        // An image that returns is a boot that did not happen; there is no boot
        // manager menu to return to, so stop here with the log intact.
        park();
    }
    log::info!("BDS: no volume carries {FALLBACK_PATH}; halting");
    park();
}

fn park() -> ! {
    loop {
        // SAFETY: waiting for an interrupt has no effect on memory; the timer
        // keeps waking the core, which goes straight back to sleep.
        unsafe { core::arch::asm!("wfi", options(nomem, nostack)) }
    }
}

/// Installs the BDS protocol. The core calls it once dispatch is finished.
pub struct Boot;

#[component]
impl Boot {
    fn entry_point(self, protocols: Service<dyn ProtocolServices>, image: Handle) -> Result<()> {
        crate::tables::init(*protocols, *image).ok_or(EfiError::NotFound)?;

        // `BDS` is a static of the structure the GUID names, and it outlives
        // the boot.
        let bds_ptr = ProtocolPtr::from_raw(&BDS as *const BdsProtocol as *mut c_void)
            .ok_or(EfiError::InvalidParameter)?;
        protocols.install_interface(None, PROTOCOL_GUID, bds_ptr)?;
        Ok(())
    }
}
