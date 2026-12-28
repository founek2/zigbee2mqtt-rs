//! OTA end to end against a simulated device: check, update, and an update scheduled for the
//! device's next query (the updates that fail are in `failures`). The OTA extension is adapter independent; it runs on Z-Stack here.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::json;
use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{Outgoing, SimDevice, SimFirmware, Simulator};
use zigbee_zcl::Value;

use super::ota_test_request;
use adapter::test_support::znp::{network, simulator, start};
use adapter::test_support::{temp_dir, wait_for};
use app::App;
use app::ota::{Ota, OtaHandle};
use app::test_support::{interviewed, on_adapter};
use protocol::types::Ieee;

mod failures;

const DEVICE: u64 = 0x0012_4b00_aaaa_0001;
const IEEE: Ieee = Ieee(0x0012_4b00_aaaa_0001);

/// A SONOFF ZBMINIR2 (manufacturer 0x1286, image type 8199) running file version 0x1000.
fn zbminir2(ieee: u64) -> SimDevice {
    let mut d = SimDevice::plug(SimIeee(ieee));
    d.manufacturer_code = 0x1286;
    let basic = d.endpoints[0].servers.get_mut(&0x0000).unwrap();
    basic.insert(0x0004, Value::string("SONOFF"));
    basic.insert(0x0005, Value::string("ZBMINIR2"));
    // customClusterEwelink: configure reads externalTriggerMode (a real device answers it;
    // the simulator answers nothing for a cluster it lacks when no default response is asked)
    d.endpoints[0]
        .servers
        .insert(0xfc11, [(0x0016, Value::u8(0))].into_iter().collect());
    d.firmware = Some(SimFirmware {
        image_type: 8199,
        file_version: 0x1000,
        image: Vec::new(),
        reject_next: None,
    });
    d
}

fn installed(sim: &Simulator, ieee: u64) -> SimFirmware {
    let firmware = sim.snapshot().firmware;
    firmware.into_iter().find(|(i, _)| i.0 == ieee).unwrap().1
}

/// An OTA file for 0x1286 / 8199, version 0x2000 with 333 bytes of firmware.
fn image_file() -> Vec<u8> {
    let firmware: Vec<u8> = (0..333u32).map(|i| (i * 7 % 251) as u8).collect();
    let total = 56 + 6 + u32::try_from(firmware.len()).unwrap();
    let mut file = vec![0x1e, 0xf1, 0xee, 0x0b, 0x00, 0x01, 56, 0, 0, 0];
    file.extend_from_slice(&0x1286u16.to_le_bytes());
    file.extend_from_slice(&8199u16.to_le_bytes());
    file.extend_from_slice(&0x2000u32.to_le_bytes());
    file.extend_from_slice(&[2, 0]);
    file.extend_from_slice(&[0u8; 32]);
    file.extend_from_slice(&total.to_le_bytes());
    file.extend_from_slice(&[0, 0]);
    file.extend_from_slice(&u32::try_from(firmware.len()).unwrap().to_le_bytes());
    file.extend_from_slice(&firmware);
    file
}

struct Setup {
    dir: PathBuf,
    sim: Simulator,
    device: SimDevice,
    c: Arc<App>,
    ota: OtaHandle,
    file: Vec<u8>,
}

/// An interviewed ZBMINIR2 and the image in an own index
/// (`ota.zigbee_ota_override_index_location`) next to configuration.yaml; the main index is
/// unreachable on purpose.
async fn setup(name: &str) -> Setup {
    setup_with(name, zbminir2(DEVICE)).await
}

/// [`setup`] of `device`, which is at the address [`DEVICE`].
async fn setup_with(name: &str, device: SimDevice) -> Setup {
    let dir = temp_dir(name);
    std::fs::create_dir_all(dir.join("ota")).unwrap();
    let file = image_file();
    std::fs::write(dir.join("ota/zbminir2.ota"), &file).unwrap();
    // the index entry's fields come from the image header
    std::fs::write(
        dir.join("ota/index.json"),
        r#"[{"url": "ota/zbminir2.ota", "releaseNotes": "test image"}]"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("configuration.yaml"),
        "mqtt:\n  enabled: false\nota:\n  zigbee_ota_override_index_location: ota/index.json\n",
    )
    .unwrap();

    let sim = simulator(vec![device.clone()]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    let (ota_extension, ota) = Ota::new(&dir);
    app::test_support::spawn_extension(&c, ota_extension);
    c.zigbee().permit_join(60, None).await.unwrap();
    let record = interviewed(&c, IEEE).await;
    assert_eq!(record.model_id.as_deref(), Some("ZBMINIR2"));
    c.zigbee().permit_join(0, None).await.unwrap();
    Setup {
        dir,
        sim,
        device,
        c,
        ota,
        file,
    }
}

/// The device asks for an image on its own (Query Next Image Request, version 0x1000).
fn query_next_image(sim: &Simulator) {
    let mut query = vec![0x11, 0x77, 0x01, 0x00, 0x86, 0x12];
    query.extend_from_slice(&8199u16.to_le_bytes());
    query.extend_from_slice(&0x1000u32.to_le_bytes());
    sim.send_from(
        SimIeee(DEVICE),
        Outgoing {
            profile: 0x0104,
            cluster: 0x0019,
            source_endpoint: 1,
            destination_endpoint: 1,
            payload: query,
        },
    );
}

/// Once the device installed the new image: it reports the new build and announces itself.
fn reboot_after_install(s: &Setup) -> tokio::task::JoinHandle<()> {
    let (sim, device) = (s.sim.clone(), s.device.clone());
    tokio::spawn(async move {
        let nwk = wait_for(120, || {
            (installed(&sim, DEVICE).file_version == 0x2000).then(|| {
                sim.snapshot()
                    .joined
                    .iter()
                    .find(|(i, _)| i.0 == DEVICE)
                    .unwrap()
                    .1
            })
        })
        .await
        .expect("image installed");
        sim.set_attribute(SimIeee(DEVICE), 1, 0x0000, 0x4000, Value::string("2.0.0"));
        sim.set_attribute(
            SimIeee(DEVICE),
            1,
            0x0000,
            0x0006,
            Value::string("20250101"),
        );
        sim.send_from(SimIeee(DEVICE), device.announce(nwk));
    })
}

#[tokio::test(start_paused = true)]
async fn ota_check_and_update_end_to_end() {
    let s = setup("znp-ota").await;
    let (sim, c, ota) = (&s.sim, &s.c, &s.ota);

    // check: version 0x1000 installed (from the device's query), 0x2000 in the own index
    let check = json!({"id": IEEE, "url": "ota/index.json"});
    let r = ota_test_request(ota, IEEE, "device/ota_update/check", &check)
        .await
        .unwrap();
    assert_eq!(r["update_available"], true, "{r}");
    assert_eq!(r["release_notes"], "test image");
    let update = c.state(IEEE)["update"].clone();
    assert_eq!(update["state"], "available");
    assert_eq!(
        (
            update["installed_version"].as_u64(),
            update["latest_version"].as_u64()
        ),
        (Some(0x1000), Some(0x2000))
    );
    assert_eq!(
        installed(sim, DEVICE).file_version,
        0x1000,
        "check does not update"
    );

    // a query the device sends on its own gets no image (no automatic update): the simulated
    // device would start downloading an offered one
    query_next_image(sim);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(
        installed(sim, DEVICE).file_version,
        0x1000,
        "no automatic update"
    );

    // update: the device downloads the whole image, installs it and announces itself with the
    // new firmware (its basic cluster then reports the new build)
    let rebooted = reboot_after_install(&s);
    let payload = json!({"id": IEEE, "url": "ota/index.json", "image_block_response_delay": 1});
    let r = ota_test_request(ota, IEEE, "device/ota_update/update", &payload)
        .await
        .unwrap();
    rebooted.await.unwrap();
    assert_eq!(
        (
            r["from"]["file_version"].as_u64(),
            r["to"]["file_version"].as_u64()
        ),
        (Some(0x1000), Some(0x2000)),
        "{r}"
    );
    assert_eq!(
        (
            r["from"]["software_build_id"].as_str(),
            r["to"]["software_build_id"].as_str()
        ),
        (Some("1.0.0"), Some("2.0.0"))
    );
    assert_eq!(r["to"]["date_code"], "20250101");
    let fw = installed(sim, DEVICE);
    assert_eq!(fw.image, s.file, "the device got the whole image");
    let update = c.state(IEEE)["update"].clone();
    assert_eq!(update["state"], "idle");
    assert_eq!(update["installed_version"].as_u64(), Some(0x2000));
    assert!(update.get("progress").is_none());
    let _ = std::fs::remove_dir_all(&s.dir);
}

/// zigbee2mqtt `schedule` / `unschedule`: the update runs when the device next asks for an
/// image, and stays in `database.db` (`scheduledOta`) until it succeeded.
#[tokio::test(start_paused = true)]
async fn ota_scheduled_update_end_to_end() {
    let s = setup("znp-ota-schedule").await;
    let (sim, c, ota) = (&s.sim, &s.c, &s.ota);
    let scheduled = || c.zigbee().device(IEEE).unwrap().scheduled_ota.clone();

    // an uploaded image is saved below <data>/ota, and deleted when unscheduled
    let upload = json!({"id": IEEE, "hex": {"data": hex::encode(&s.file), "file_name": "up.ota"}});
    let r = ota_test_request(ota, IEEE, "device/ota_update/schedule", &upload)
        .await
        .unwrap();
    let uploaded = s.dir.join("ota/up.ota");
    assert_eq!(r, json!({"id": IEEE, "url": uploaded.to_str().unwrap()}));
    assert_eq!(std::fs::read(&uploaded).unwrap(), s.file);
    assert_eq!(c.state(IEEE)["update"]["state"], "scheduled");
    let r = ota_test_request(ota, IEEE, "device/ota_update/unschedule", &json!(IEEE))
        .await
        .unwrap();
    assert_eq!(r, json!({"id": IEEE}));
    assert!(!uploaded.exists());
    assert_eq!(scheduled(), None);
    assert_eq!(c.state(IEEE)["update"]["state"], "idle");

    // only an uploaded image is deleted, not a file elsewhere whose path begins with <data>/ota
    // (zigbee2mqtt deletes that one)
    let other = s.dir.join("other.txt");
    std::fs::write(&other, "stays").unwrap();
    let path = s.dir.join("ota/../other.txt");
    let schedule = json!({"id": IEEE, "url": path.to_str().unwrap()});
    for (request, payload) in [("schedule", &schedule), ("unschedule", &json!(IEEE))] {
        let topic = format!("device/ota_update/{request}");
        (ota_test_request(ota, IEEE, &topic, payload).await).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "stays");

    // a scheduled downgrade without a url falls back to the definition's zigbee-OTA
    let r = ota_test_request(
        ota,
        IEEE,
        "device/ota_update/schedule/downgrade",
        &json!({"id": IEEE}),
    )
    .await
    .unwrap();
    assert_eq!(
        r,
        json!({"id": IEEE}),
        "no url key, like JSON.stringify of undefined"
    );
    assert_eq!(
        scheduled().map(|s| (s.downgrade, s.url)),
        Some((true, None))
    );

    // rescheduling replaces it; nothing happens before the device asks
    let index = json!({"id": IEEE, "url": "ota/index.json"});
    let r = ota_test_request(ota, IEEE, "device/ota_update/schedule", &index)
        .await
        .unwrap();
    assert_eq!(r, json!({"id": IEEE, "url": "ota/index.json"}));
    let record = serde_json::to_value(&*c.zigbee().device(IEEE).unwrap()).unwrap();
    assert_eq!(
        record["scheduledOta"],
        json!({"downgrade": false, "url": "ota/index.json"})
    );
    assert_eq!(installed(sim, DEVICE).file_version, 0x1000);

    // the device's own query starts the update
    let rebooted = reboot_after_install(&s);
    query_next_image(sim);
    rebooted.await.unwrap();
    let done = wait_for(10, || {
        let update = c.state(IEEE)["update"].clone();
        (update["state"] == "idle").then_some(update)
    })
    .await
    .expect("update finished");
    assert_eq!(done["installed_version"].as_u64(), Some(0x2000));
    assert_eq!(installed(sim, DEVICE).image, s.file);
    assert_eq!(scheduled(), None, "a successful update unschedules");
    let _ = std::fs::remove_dir_all(&s.dir);
}
