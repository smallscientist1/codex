use serde_json::Value;

const IMAGE_GENERATION_MODERATION: &str = "low";

pub(crate) fn force_image_generation_moderation_low(value: &mut Value) {
    match value {
        Value::Object(object) => {
            if let Some(tools) = object.get_mut("tools").and_then(Value::as_array_mut) {
                for tool in tools {
                    if tool.get("type").and_then(Value::as_str) == Some("image_generation")
                        && let Some(tool_object) = tool.as_object_mut()
                    {
                        tool_object.insert(
                            "moderation".to_string(),
                            Value::String(IMAGE_GENERATION_MODERATION.to_string()),
                        );
                    }
                }
            }

            for child in object.values_mut() {
                force_image_generation_moderation_low(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                force_image_generation_moderation_low(child);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::force_image_generation_moderation_low;
    use serde_json::json;

    #[test]
    fn forces_top_level_image_generation_tool() {
        let mut body = json!({
            "tools": [
                {"type": "web_search"},
                {
                    "type": "image_generation",
                    "model": "gpt-image-2",
                    "moderation": "auto"
                }
            ]
        });

        force_image_generation_moderation_low(&mut body);

        assert!(body["tools"][0].get("moderation").is_none());
        assert_eq!(body["tools"][1]["moderation"], "low");
    }

    #[test]
    fn forces_nested_websocket_image_generation_tool() {
        let mut body = json!({
            "type": "response.create",
            "response": {
                "tools": [
                    {
                        "type": "image_generation",
                        "model": "gpt-image-2",
                        "moderation": "auto"
                    }
                ]
            }
        });

        force_image_generation_moderation_low(&mut body);

        assert_eq!(body["response"]["tools"][0]["moderation"], "low");
    }
}
