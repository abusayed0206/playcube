//! Key/value store in flash for config and the BLE bond.
use core::ops::Range;

use embassy_embedded_hal::adapter::BlockingAsync;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex as Raw;
use embassy_sync::mutex::Mutex;
use esp_hal::peripherals::FLASH;
use esp_storage::FlashStorage;
use sequential_storage::cache::NoCache;
use sequential_storage::map;

pub const KEY_CONFIG: u8 = 0;
pub const KEY_BOND: u8 = 1;

// shortcut: last 64 KiB of the XIAO's 8 MiB flash, outside the default app partition.
// Move to a named partition in a custom partitions.csv if the app ever grows past 4 MiB.
const RANGE: Range<u32> = 0x7F_0000..0x80_0000;

static FLASH_DEV: Mutex<Raw, Option<BlockingAsync<FlashStorage<'static>>>> = Mutex::new(None);

pub async fn init(flash: FLASH<'static>) {
    FLASH_DEV.lock().await.replace(BlockingAsync::new(FlashStorage::new(flash)));
}

/// Returns the stored bytes, or None if missing or the flash region is unreadable.
pub async fn load(key: u8, buf: &mut [u8]) -> Option<&[u8]> {
    let mut guard = FLASH_DEV.lock().await;
    let flash = guard.as_mut()?;
    map::fetch_item::<u8, &[u8], _>(flash, RANGE, &mut NoCache::new(), buf, &key)
        .await
        .ok()
        .flatten()
}

pub async fn save(key: u8, value: &[u8]) {
    let mut buf = [0u8; 64];
    let mut guard = FLASH_DEV.lock().await;
    if let Some(flash) = guard.as_mut() {
        if map::store_item(flash, RANGE, &mut NoCache::new(), &mut buf, &key, &value).await.is_err() {
            // Corrupt/foreign data in the region: wipe and retry once rather than never saving.
            let _ = sequential_storage::erase_all(flash, RANGE).await;
            let _ = map::store_item(flash, RANGE, &mut NoCache::new(), &mut buf, &key, &value).await;
        }
    }
}
