// Converters local to herdsman's src/devices/datek.ts (`fzLocal`). Scripts use them with
// `import "local";` as `local::fz_metering_datek()`.

// fzLocal.metering_datek: fz.metering without the incorrect energy values of 0 the device reports
fn fz_metering_datek() {
    #{
        cluster: "seMetering",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            let result = fz::metering().convert(msg, meta);
            if type_of(result) == "map" && "energy" in result && result.energy == 0 {
                result.remove("energy");
            }
            result
        }
    }
}
