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
    (
        "OnePlus",
        Phone,
        // OPPO makes OnePlus phones too, so only these `CPH` codes are OnePlus.
        r"\bONEPLUS\b|\b(?:IN|KB|LE|NE|PJ[A-Z])2\d{3}\b|\bCPH2(?:381|389|399|401|409|411|413|415|417|419|423|447|449|451|459|465|467|469|487|491|493|513|515|551|569|573|581|583|585|605|609|611|613|619|621|645|647|649|653|655|661|663|691|709|717|719|747|769)\b",
    ),
    ("Oppo", Phone, r"\bOPPO\b|\b(?:CPH|PCH|PDE|PEH)\d{4}\b"),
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
