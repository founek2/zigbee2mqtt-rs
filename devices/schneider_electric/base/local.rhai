// Converters local to herdsman's src/devices/schneider_electric.ts (`fzLocal`) that several
// definitions share. Scripts use them with `import "local";` as `local::fz_eko09738_metering()`.

// fzLocal.EKO09738_metering: fz.metering with the power in kW (the meter reports W)
fn fz_eko09738_metering() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = fz::metering().convert(msg, meta);
           if result != () && result.power != () {
               result.power /= 1000.0;
           }
           result
       } }
}
