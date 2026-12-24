// Third Reality 3RSM0147Z — Smart Soil Moisture Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSM0147Z").
//
// `thirdRealitySoilMoisture()`: the soil moisture comes from msSoilMoisture, or, on a device
// without that cluster, from msRelativeHumidity; the get and the configure use the first
// endpoint with the cluster.

fn has_input(device, cluster_id) {
    device.endpoints.some(|ep| cluster_id in ep.input_clusters)
}

// `supportsNativeSoilMoisture`: msSoilMoisture (0x0408) on an endpoint (the dummy device has it)
fn native_soil_moisture(device) {
    is_dummy_device(device) || has_input(device, 0x0408)
}

// `getMeasurementEndpoint`: msSoilMoisture's endpoint, else msRelativeHumidity's (0x0405), else
// the first
fn measurement_endpoint(device) {
    for cluster_id in [0x0408, 0x0405] {
        let found = device.endpoints.filter(|ep| cluster_id in ep.input_clusters);
        if !found.is_empty() {
            return found[0].id;
        }
    }
    device.endpoints[0].id
}

fn soil_moisture_of(msg) {
    if msg.data.measuredValue == () {
        return ();
    }
    assert_number(msg.data.measuredValue);
    #{ soil_moisture: msg.data.measuredValue / 100.0 }
}

fn third_reality_soil_moisture() {
    extend(#{
        // `e.soil_moisture().withAccess(ea.STATE_GET)`
        exposes: |device, options| [e::numeric("soil_moisture", access::STATE_GET).with_unit("%").with_description("Measured soil moisture value")],
        from_zigbee: [
            #{ cluster: "msSoilMoisture", types: ["attributeReport", "readResponse"],
               convert: |msg, meta| soil_moisture_of(msg) },
            #{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"],
               convert: |msg, meta| if native_soil_moisture(meta.device) { () } else { soil_moisture_of(msg) } },
        ],
        to_zigbee: [
            #{ key: ["soil_moisture"],
               convert_get: |key, meta| {
                   let cluster = if native_soil_moisture(meta.device) { "msSoilMoisture" } else { "msRelativeHumidity" };
                   [zcl::read(cluster, ["measuredValue"], #{ endpoint: measurement_endpoint(meta.device) })]
               } },
        ],
        configure: [
            zcl::computed(|meta| {
                let ep = #{ endpoint: measurement_endpoint(meta.device) };
                if native_soil_moisture(meta.device) {
                    [zcl::bind("msSoilMoisture", ep), zcl::report("msSoilMoisture", "measuredValue", 10, 3600, 100, ep)]
                } else {
                    [zcl::bind("msRelativeHumidity", ep), zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, ep)]
                }
            }),
        ],
    })
}

device(#{
    zigbee_model: ["3RSM0147Z"],
    model: "3RSM0147Z",
    vendor: "Third Reality",
    description: "Smart Soil Moisture Sensor",
    ota: true,

    extend: [
        temperature(),
        third_reality_soil_moisture(),
        battery(),
        custom_cluster("3rSoilSpecialCluster", 65281, #{ "celsiusDegreeCalibration": #{ id: 49, type: 41, write: true, min: -32768 }, "humidityCalibration": #{ id: 50, type: 41, write: true, min: -32768 }, "fahrenheitDegreeCalibration": #{ id: 51, type: 41, write: true, min: -32768 } }, #{ manufacturer_code: 5127 }),
    ],
});
