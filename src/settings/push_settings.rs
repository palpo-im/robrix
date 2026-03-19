use makepad_widgets::{*, radio_button::RadioButtonAction};

use crate::{
    push_notifications::{
        self, PushGatewayType, PushPreferences,
        DEFAULT_SYGNAL_GATEWAY_URL, DEFAULT_BUGLE_GATEWAY_URL,
    },
    shared::{
        popup_list::{PopupKind, enqueue_popup_notification},
        styles::*,
    },
};

live_design! {
    use link::theme::*;
    use link::shaders::*;
    use link::widgets::*;

    use crate::shared::helpers::*;
    use crate::shared::styles::*;

    /// Push notification settings section in the settings screen.
    pub PushSettings = {{PushSettings}} {
        width: Fill, height: Fit
        flow: Down

        <TitleLabel> {
            text: "Push Notifications"
        }

        // Enable / disable push notifications
        <View> {
            width: Fill, height: Fit
            flow: Right
            align: {y: 0.5}
            padding: {left: 5, right: 5, top: 5, bottom: 5}

            <SubsectionLabel> {
                width: Fit
                text: "Enable push notifications"
            }
            <Filler> {}
            push_enabled_check = <CheckBox> {
                width: Fit, height: Fit
                margin: {right: 10}
            }
        }
        <Label> {
            width: Fill, height: Fit
            padding: {left: 5, bottom: 10}
            draw_text: {
                text_style: {font_size: 10.0},
                color: (MESSAGE_TEXT_COLOR)
            }
            text: "Receive notifications when the app is in the background (mobile only)."
        }

        // Push gateway type selector
        <SubsectionLabel> {
            text: "Push Gateway:"
        }
        <Label> {
            width: Fill, height: Fit
            padding: {left: 5, bottom: 5}
            draw_text: {
                text_style: {font_size: 10.0},
                color: (MESSAGE_TEXT_COLOR)
            }
            text: "Select Bugle for reliable delivery in mainland China via domestic Android OEM providers (JPush, Huawei, Xiaomi, OPPO, vivo, HONOR)."
        }

        <View> {
            width: Fill, height: Fit
            flow: Down
            padding: {left: 5, right: 5, top: 5, bottom: 5}
            spacing: 8

            // Sygnal option
            <View> {
                width: Fill, height: Fit
                flow: Right
                align: {y: 0.5}
                spacing: 8

                radio_sygnal = <RadioButton> {
                    width: Fit, height: Fit
                    label: "Sygnal (FCM / APNs)"
                }
            }
            <Label> {
                width: Fill, height: Fit
                padding: {left: 25}
                draw_text: {
                    text_style: {font_size: 9.5},
                    color: (MESSAGE_TEXT_COLOR)
                }
                text: "Standard push via Firebase Cloud Messaging and Apple Push Notification service."
            }

            // Bugle option
            <View> {
                width: Fill, height: Fit
                flow: Right
                align: {y: 0.5}
                spacing: 8

                radio_bugle = <RadioButton> {
                    width: Fit, height: Fit
                    label: "Bugle (China domestic push)"
                }
            }
            <Label> {
                width: Fill, height: Fit
                padding: {left: 25}
                draw_text: {
                    text_style: {font_size: 9.5},
                    color: (MESSAGE_TEXT_COLOR)
                }
                text: "Domestic push for mainland China via JPush, Huawei, Xiaomi, OPPO, vivo, and HONOR."
            }

            // Custom option
            <View> {
                width: Fill, height: Fit
                flow: Right
                align: {y: 0.5}
                spacing: 8

                radio_custom = <RadioButton> {
                    width: Fit, height: Fit
                    label: "Custom gateway"
                }
            }
        }

        // Push gateway URL input
        <SubsectionLabel> {
            margin: {top: 10}
            text: "Gateway URL:"
        }
        <View> {
            width: Fill, height: Fit
            flow: Right
            align: {y: 0.5}
            padding: {left: 5, right: 5, top: 2, bottom: 5}
            spacing: 8

            gateway_url_input = <TextInput> {
                width: Fill, height: Fit
                empty_message: "https://push.example.com/_matrix/push/v1/notify"
                draw_text: {
                    text_style: {font_size: 11.0}
                }
            }
        }

        // Show message preview toggle
        <View> {
            width: Fill, height: Fit
            flow: Right
            align: {y: 0.5}
            padding: {left: 5, right: 5, top: 10, bottom: 5}

            <SubsectionLabel> {
                width: Fit
                text: "Show message preview in push"
            }
            <Filler> {}
            preview_check = <CheckBox> {
                width: Fit, height: Fit
                margin: {right: 10}
            }
        }
        <Label> {
            width: Fill, height: Fit
            padding: {left: 5, bottom: 10}
            draw_text: {
                text_style: {font_size: 10.0},
                color: (MESSAGE_TEXT_COLOR)
            }
            text: "Display message content in push notifications. Disable for privacy."
        }

        // Save button
        <View> {
            width: Fill, height: Fit
            align: {x: 1.0}
            padding: {top: 5, right: 5, bottom: 10}

            save_push_settings_button = <RoundedView> {
                width: Fit, height: Fit
                align: {x: 0.5, y: 0.5}
                padding: {left: 15, right: 15, top: 8, bottom: 8}
                draw_bg: {
                    color: (COLOR_ACCEPT_GREEN)
                    radius: 4.0
                }
                cursor: Hand

                save_label = <Label> {
                    draw_text: {
                        text_style: {font_size: 11.0},
                        color: #fff
                    }
                    text: "Save Push Settings"
                }
            }
        }
    }
}

/// Push notification settings widget.
#[derive(Live, LiveHook, Widget)]
pub struct PushSettings {
    #[deref] view: View,
    #[rust] prefs: PushPreferences,
    #[rust] loaded: bool,
}

impl Widget for PushSettings {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);

        if let Event::Actions(actions) = event {
            // Load preferences on first interaction if not loaded
            if !self.loaded {
                self.load_and_populate(cx);
            }

            // Radio button selections — detect RadioButtonAction::Clicked
            let sygnal_uid = self.view.radio_button(ids!(radio_sygnal)).widget_uid();
            let bugle_uid = self.view.radio_button(ids!(radio_bugle)).widget_uid();
            let custom_uid = self.view.radio_button(ids!(radio_custom)).widget_uid();
            for action in actions {
                if let Some(action) = action.as_widget_action() {
                    if let RadioButtonAction::Clicked = action.cast() {
                        if action.widget_uid == sygnal_uid {
                            self.prefs.gateway_type = PushGatewayType::Sygnal;
                            self.prefs.gateway_url = DEFAULT_SYGNAL_GATEWAY_URL.to_owned();
                            self.set_radio_active(cx, ids!(radio_bugle), false);
                            self.set_radio_active(cx, ids!(radio_custom), false);
                            self.update_url_field(cx);
                        } else if action.widget_uid == bugle_uid {
                            self.prefs.gateway_type = PushGatewayType::Bugle;
                            self.prefs.gateway_url = DEFAULT_BUGLE_GATEWAY_URL.to_owned();
                            self.set_radio_active(cx, ids!(radio_sygnal), false);
                            self.set_radio_active(cx, ids!(radio_custom), false);
                            self.update_url_field(cx);
                        } else if action.widget_uid == custom_uid {
                            self.prefs.gateway_type = PushGatewayType::Custom;
                            self.set_radio_active(cx, ids!(radio_sygnal), false);
                            self.set_radio_active(cx, ids!(radio_bugle), false);
                            self.update_url_field(cx);
                        }
                    }
                }
            }

            // Checkbox toggles
            if let Some(value) = self.view.check_box(ids!(push_enabled_check)).changed(actions) {
                self.prefs.enabled = value;
            }
            if let Some(value) = self.view.check_box(ids!(preview_check)).changed(actions) {
                self.prefs.show_message_preview = value;
            }

            // Gateway URL text input changed
            if let Some(new_url) = self.view.text_input(ids!(gateway_url_input)).changed(actions) {
                self.prefs.gateway_url = new_url;
            }

            // Save button
            if self.view.view(ids!(save_push_settings_button)).finger_up(actions).is_some() {
                self.save_preferences(cx);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.loaded {
            self.load_and_populate_draw(cx);
        }
        self.view.draw_walk(cx, scope, walk)
    }
}

impl PushSettings {
    fn load_and_populate(&mut self, cx: &mut Cx) {
        self.prefs = push_notifications::load_push_preferences();
        self.loaded = true;
        self.populate_ui(cx);
    }

    fn load_and_populate_draw(&mut self, _cx: &mut Cx2d) {
        self.prefs = push_notifications::load_push_preferences();
        self.loaded = true;
    }

    fn populate_ui(&mut self, cx: &mut Cx) {
        // Set checkbox states
        self.view.check_box(ids!(push_enabled_check)).set_active(cx, self.prefs.enabled);
        self.view.check_box(ids!(preview_check)).set_active(cx, self.prefs.show_message_preview);

        // Set radio button state — use apply_over to mark the selected one as active.
        // We select the appropriate radio button by toggling animator state.
        let (sygnal, bugle, custom) = match self.prefs.gateway_type {
            PushGatewayType::Sygnal => (true, false, false),
            PushGatewayType::Bugle => (false, true, false),
            PushGatewayType::Custom => (false, false, true),
        };
        self.set_radio_active(cx, ids!(radio_sygnal), sygnal);
        self.set_radio_active(cx, ids!(radio_bugle), bugle);
        self.set_radio_active(cx, ids!(radio_custom), custom);

        // Set URL input
        self.view.text_input(ids!(gateway_url_input)).set_text(cx, &self.prefs.gateway_url);
        self.view.redraw(cx);
    }

    fn set_radio_active(&mut self, cx: &mut Cx, path: &[LiveId], active: bool) {
        if let Some(mut inner) = self.view.radio_button(path).borrow_mut() {
            if active {
                inner.animator_play(cx, ids!(active.on));
            } else {
                inner.animator_play(cx, ids!(active.off));
            }
        }
    }

    fn update_url_field(&mut self, cx: &mut Cx) {
        self.view.text_input(ids!(gateway_url_input)).set_text(cx, &self.prefs.gateway_url);
        self.view.redraw(cx);
    }

    fn save_preferences(&mut self, _cx: &mut Cx) {
        match push_notifications::save_push_preferences(&self.prefs) {
            Ok(()) => {
                enqueue_popup_notification(
                    "Push notification settings saved.".to_owned(),
                    PopupKind::Success,
                    None,
                );
            }
            Err(e) => {
                error!("Failed to save push preferences: {e}");
                enqueue_popup_notification(
                    format!("Failed to save push settings: {e}"),
                    PopupKind::Error,
                    None,
                );
            }
        }
    }

    /// Called externally to re-populate the widget (e.g., when settings screen opens).
    pub fn show(&mut self, cx: &mut Cx) {
        self.load_and_populate(cx);
    }
}

impl PushSettingsRef {
    pub fn show(&self, cx: &mut Cx) {
        let Some(mut inner) = self.borrow_mut() else { return };
        inner.show(cx);
    }
}
