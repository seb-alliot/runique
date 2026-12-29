use tokio;

struct MockMessage {
    pub template: Vec<String>,
}

impl MockMessage {
    fn new() -> Self {
        Self { template: vec![] }
    }

    async fn success(&mut self, content: &str) -> Result<(), ()> {
        self.template.push(format!("success: {}", content));
        Ok(())
    }

    async fn error(&mut self, content: &str) -> Result<(), ()> {
        self.template.push(format!("error: {}", content));
        Ok(())
    }

    async fn info(&mut self, content: &str) -> Result<(), ()> {
        self.template.push(format!("info: {}", content));
        Ok(())
    }

    async fn warning(&mut self, content: &str) -> Result<(), ()> {
        self.template.push(format!("warning: {}", content));
        Ok(())
    }
}

#[tokio::test]
async fn test_success_macro() {
    let mut msg = MockMessage::new();
    success!(msg => "Test message 1", "Test message 2");
    assert_eq!(
        msg.template,
        vec!["success: Test message 1", "success: Test message 2"]
    );
}

#[tokio::test]
async fn test_error_macro() {
    let mut msg = MockMessage::new();
    error!(msg => "Error 1", "Error 2");
    assert_eq!(msg.template, vec!["error: Error 1", "error: Error 2"]);
}

#[tokio::test]
async fn test_info_macro() {
    let mut msg = MockMessage::new();
    info!(msg => "Info 1", "Info 2");
    assert_eq!(msg.template, vec!["info: Info 1", "info: Info 2"]);
}

#[tokio::test]
async fn test_warning_macro() {
    let mut msg = MockMessage::new();
    warning!(msg => "Warning 1", "Warning 2");
    assert_eq!(
        msg.template,
        vec!["warning: Warning 1", "warning: Warning 2"]
    );
}

#[tokio::test]
async fn test_flash_now_macro() {
    let messages = flash_now!(success => "Immediate success", "Another success");
    assert_eq!(messages.len(), 2);
}
