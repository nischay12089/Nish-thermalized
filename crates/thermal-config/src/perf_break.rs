//! `/odm/etc/thermalbreakboostconfig.xml` `<PerfBreak>` parser (Boost controller input).

use thermal_types::{PerfBreakConfig, PerfBreakTier};

fn extract_xml_attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let pat = format!("{attr}=\"");
    let start = tag.find(&pat)? + pat.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

/// Parses `/odm/etc/thermalbreakboostconfig.xml` `<PerfBreak>` configurations.
pub fn parse_perf_break_xml(xml: &str) -> Vec<PerfBreakConfig> {
    let mut configs = Vec::new();
    let mut cur_cfg: Option<PerfBreakConfig> = None;

    let mut idx = 0;
    while let Some(open) = xml[idx..].find('<') {
        let tag_start = idx + open;
        let Some(close) = xml[tag_start..].find('>') else {
            break;
        };
        let tag = xml[tag_start + 1..tag_start + close].trim();
        idx = tag_start + close + 1;

        if tag.starts_with("!--") {
            continue;
        }
        if tag.starts_with("Config ") {
            let hint = extract_xml_attr(tag, "Hint")
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);
            let scene = extract_xml_attr(tag, "Scence")
                .or_else(|| extract_xml_attr(tag, "Scene"))
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);
            cur_cfg = Some(PerfBreakConfig {
                hint,
                scene,
                tiers: Vec::new(),
            });
        } else if tag.starts_with("/Config") {
            if let Some(mut c) = cur_cfg.take() {
                c.tiers.sort_by_key(|t| t.trig_temp_mc);
                configs.push(c);
            }
        } else if tag.starts_with("Child ") {
            if let Some(ref mut c) = cur_cfg {
                if let Some(trig) = extract_xml_attr(tag, "Trig").and_then(|s| s.parse::<i32>().ok())
                {
                    let t0 = extract_xml_attr(tag, "Target0").unwrap_or("").trim().to_string();
                    let t1 = extract_xml_attr(tag, "Target1").unwrap_or(&t0).trim().to_string();
                    let t2 = extract_xml_attr(tag, "Target2").unwrap_or(&t1).trim().to_string();
                    c.tiers.push(PerfBreakTier {
                        trig_temp_mc: trig,
                        targets: [t0, t1, t2],
                    });
                }
            }
        }
    }
    configs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_perf_break_xml() {
        let xml = r#"
<BoostConfigs>
    <PerfBreak>
        <Config Hint="4224" Scence="0">
            <Child Trig="35000"
                Target0="boost:1 cpu0:1900800 cpu2:2803200 cpu5:2702200 cpu7:2841600"
                Target1="boost:1 cpu0:1900800 cpu2:2803200 cpu5:2702200 cpu7:2841600"
                Target2="boost:1 cpu0:1785600 cpu2:2611200 cpu5:2611200 cpu7:2745600"/>
        </Config>
    </PerfBreak>
</BoostConfigs>"#;
        let cfgs = parse_perf_break_xml(xml);
        assert_eq!(cfgs.len(), 1);
        assert_eq!(cfgs[0].hint, 4224);
        assert_eq!(cfgs[0].tiers[0].trig_temp_mc, 35000);
    }
}
