use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Capabilities {
    pub summary: bool,
    pub body: bool,
    pub appname: bool,
    pub icon: bool,
    pub subtitle: bool,
    pub sound: bool,
    pub timeout: bool,
    pub urgency: bool,
    pub actions: bool,
    pub hints: bool,
}

impl Capabilities {
    pub fn supported_features(&self) -> Vec<&'static str> {
        let mut features = Vec::new();
        if self.summary {
            features.push("summary");
        }
        if self.body {
            features.push("body");
        }
        if self.appname {
            features.push("appname");
        }
        if self.icon {
            features.push("icon");
        }
        if self.subtitle {
            features.push("subtitle");
        }
        if self.sound {
            features.push("sound");
        }
        features
    }

    pub fn unsupported_features(&self) -> Vec<&'static str> {
        let mut features = Vec::new();
        if !self.timeout {
            features.push("timeout");
        }
        if !self.urgency {
            features.push("urgency");
        }
        if !self.actions {
            features.push("actions");
        }
        if !self.hints {
            features.push("hints");
        }
        features
    }
}

pub fn get_capabilities() -> Capabilities {
    Capabilities {
        summary: true,
        body: true,
        appname: true,
        icon: true,
        subtitle: true,
        sound: true,
        timeout: false,
        urgency: false,
        actions: false,
        hints: false,
    }
}
