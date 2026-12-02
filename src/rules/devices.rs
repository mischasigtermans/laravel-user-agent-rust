//! Devices, by the name `device()` gives.
//!
//! Most makers put a model code in the user agent, and the code's scheme says whether it's a phone
//! or a tablet: Samsung's `SM-P`, `SM-T` and `SM-X` are tablets, its other `SM-` codes are phones. So each
//! maker's tablet rule comes before its phone rule, and the first match wins. A maker's name alone
//! names the device but leaves phone or tablet to the rest of the user agent.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Computer,
    Phone,
    Tablet,
    /// The maker only: phone or tablet comes from the rest of the user agent.
    Maker,
}

use Kind::{Computer, Maker, Phone, Tablet};

pub(crate) const DEVICES: &[(&str, Kind, &str)] = &[
    // Apple
    ("iPad", Tablet, r"\biPad\b"),
    ("iPhone", Phone, r"\biP(?:hone|od)\b"),
    ("Mac", Computer, r"\bMacintosh\b"),
    // Samsung
    (
        "Samsung",
        Tablet,
        r"\bSM-[PTX]\d{3}|\bGT-(?:P|N5|N8)\d{3}|\bGalaxy Tab\b",
    ),
    ("Samsung", Phone, r"\b(?:SM|GT|SGH|SCH|SPH|SHV)-[A-Z]?\d{3}"),
    ("Samsung", Maker, r"\bSAMSUNG\b|\bGalaxy\b"),
    // Google
    ("Pixel", Tablet, r"\bPixel (?:C|Tablet)\b"),
    ("Pixel", Phone, r"\bPixel\b"),
    ("Nexus", Tablet, r"\bNexus (?:7|9|10)\b"),
    ("Nexus", Phone, r"\bNexus\b"),
    // Chinese makers
    (
        "Huawei",
        Tablet,
        r"\bMediaPad\b|\bMatePad\b|\b(?:AGS\d?|BAH\d?|BG2|BTV|CMR|DBY|SCM|KOB2?|MRX|GOT|BZT)-[A-Z]",
    ),
    ("Huawei", Maker, r"\bHUAWEI\b|\bHONOR\b"),
    (
        "Huawei",
        Phone,
        r"\b[A-Z]{3}-(?:AL|AN|L|LX|N|NX|TL|TN|UL|U|NX)\d{1,2}[A-Z]?\b",
    ),
    ("Xiaomi", Tablet, r"\b(?:Mi|Xiaomi|Redmi|POCO) ?Pad\b"),
    (
        "Xiaomi",
        Phone,
        r"\bXiaomi\b|\bRedmi\b|\bPOCO(?:PHONE)?\b|\bMI \d",
    ),
    (
        "Xiaomi",
        Maker,
        r"\bM\d{4}[A-Z]\d{1,2}[A-Z]{1,2}\b|\b2\d{6,7}[A-Z]{1,3}\d?[A-Z]?\b",
    ),
    // OPPO makes OnePlus phones too, and both use `CPH` codes, so each maker gets its own. A
    // `CPH` code in neither list names no maker.
    (
        "OnePlus",
        Phone,
        concat!(
            r"\bONEPLUS\b|\b(?:IN|KB|LE|NE|PJ[A-Z])2\d{3}\b|\bCPH(?:",
            "2381|2389|2399|2401|2409|2411|2413|2415|2417|2419|2423|2447|2449|2451|2459|2465|",
            "2467|2469|2487|2491|2493|2513|2515|2551|2569|2573|2581|2583|2585|2605|2609|2611|",
            "2613|2619|2621|2645|2647|2649|2653|2655|2661|2663|2691|2707|2709|2717|2719|2723|",
            "2745|2747|2749|2767|2769|2771|2793|2795|2805|2807|2943|2955|2971|2993",
            r")\b",
        ),
    ),
    (
        "Oppo",
        Phone,
        concat!(
            r"\bOPPO\b|\b(?:PCH|PDE|PEH)\d{4}\b|\bCPH(?:",
            "1605|1607|1609|1611|1613|1701|1705|1707|1715|1717|1719|1721|1723|1725|1727|1729|",
            "1801|1803|1805|1807|1808|1809|1819|1821|1823|1825|1827|1831|1833|1835|1837|1851|",
            "1853|1859|1861|1871|1875|1877|1879|1881|1893|1901|1903|1905|1907|1909|1910|1911|",
            "1912|1913|1915|1917|1919|1920|1921|1923|1925|1931|1933|1937|1938|1939|1941|1943|",
            "1945|1951|1955|1969|1979|1983|1987|1989|2001|2005|2009|2013|2015|2021|2023|2025|",
            "2031|2035|2036|2037|2043|2048|2059|2061|2065|2067|2069|2071|2073|2077|2081|2083|",
            "2089|2091|2095|2099|2109|2113|2119|2121|2123|2125|2127|2131|2133|2135|2137|2139|",
            "2145|2159|2161|2173|2179|2185|2195|2197|2199|2201|2203|2205|2207|2209|2211|2213|",
            "2217|2219|2223|2235|2237|2239|2241|2247|2249|2251|2263|2269|2271|2273|2275|2285|",
            "2293|2303|2305|2307|2309|2321|2325|2333|2337|2339|2341|2343|2349|2351|2353|2357|",
            "2359|2363|2365|2371|2373|2375|2385|2387|2407|2421|2437|2439|2455|2457|2461|2471|",
            "2473|2477|2481|2483|2495|2499|2505|2519|2521|2523|2524|2525|2527|2529|2531|2541|",
            "2553|2557|2565|2577|2579|2591|2599|2603|2607|2617|2625|2629|2631|2637|2639|2641|",
            "2643|2651|2659|2665|2667|2669|2671|2681|2683|2687|2689|2693|2695|2697|2699|2701|",
            "2705|2711|2721|2725|2727|2729|2731|2733|2735|2737|2739|2743|2751|2753|2755|2757|",
            "2759|2761|2763|2765|2773|2777|2781|2783|2785|2789|2791|2797|2799|2801|2811|2813|",
            "2815|2817|2819|2821|2823|2825|2827|2829|2831|2835|2841|2847|2849|2851|2853|2859|",
            "2863|2865|2869|2871|2873|2889|2891|2895|2909|2911|2913|2931|2967|3007|3009|3669|",
            "21859",
            r")\b",
        ),
    ),
    ("Realme", Phone, r"\bRMX\d{4}\b"),
    ("Vivo", Phone, r"\bvivo\b|\bV\d{4}[A-Z]?\b"),
    (
        "Lenovo",
        Tablet,
        r"\bLenovo TB|\bTB-?[A-Z0-9]*\d{3,4}[A-Z]{0,2}\b|\bYT-[A-Z0-9]+\b|\bIdeaTab\b|\bYoga Tab",
    ),
    ("Lenovo", Maker, r"\bLenovo\b"),
    ("ZTE", Maker, r"\bZTE\b"),
    ("TCL", Maker, r"\bTCL\b|\bAlcatel\b|\bONE TOUCH\b"),
    // Other makers
    ("Kindle", Tablet, r"\bKindle\b|; KF[A-Z]{2,4}\b"),
    ("Motorola", Tablet, r"\bXoom\b"),
    (
        "Motorola",
        Phone,
        r"\bMotorola\b|\bmoto\b|\bXT\d{4}\b|\bDroid\b",
    ),
    ("Sony", Tablet, r"\bSGP\d{3}\b|\bXperia Tablet\b"),
    (
        "Sony",
        Phone,
        r"\bXperia\b|\b(?:[C-H]\d{4}|XL39h|SO-\d{2}[A-Z]|SOV\d{2})\b",
    ),
    ("Sony", Maker, r"\bSony"),
    ("LG", Tablet, r"\bLG-V[4-9]\d0\b"),
    (
        "LG",
        Phone,
        r"\bLG[E-]|\bLG[A-Z]{1,2}\d{3}\b|\bLM-[A-Z]\d{3}",
    ),
    ("HTC", Phone, r"\bHTC"),
    ("Nokia", Phone, r"\bNokia\b|\bLumia\b|\bTA-\d{4}\b"),
    (
        "Asus",
        Tablet,
        r"\bASUS Transformer|\b[PK]0[0-9][0-9A-Z]\b|\bME\d{3}[A-Z]{1,2}\b",
    ),
    ("Asus", Phone, r"\bASUS_|\bZenFone\b"),
    ("BlackBerry", Tablet, r"\bPlayBook\b|\bRIM Tablet\b"),
    (
        "BlackBerry",
        Phone,
        r"\bBlackBerry\b|\bBB10\b|\bBB[A-F]100\b",
    ),
    ("Nothing", Phone, r"\bA0(?:63|65|142)\b"),
    ("Fairphone", Phone, r"\bFP[3-6]\b"),
    ("Microsoft", Tablet, r"\bWindows NT [\d.]+; ARM\b"),
];
