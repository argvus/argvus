//! Login flow against greetd: submitting credentials, the replies it sends back and the status line they set.

use super::*;

impl LoginApp {
  /// Starts authentication or posts the response to the active PAM prompt.
  pub(super) fn submit(&mut self) {
    if let Some(attempt) = self.active_attempt {
      // A key repeat or an impatient second Enter must not create another
      // greetd session while the first request is still waiting for PAM.
      if self.waiting_for_prompt {
        self.waiting_for_prompt = false;
        // `take` clears the secret immediately after ownership moves to the
        // worker, minimizing how long credentials remain in UI state.
        let response = Some(std::mem::take(&mut self.password));
        self.send_command(Command::AuthResponse { attempt, response });
      }
      return;
    }
    let Some(user) = self.users.get(self.selected_user) else {
      self.set_error("no_login_user");
      return;
    };
    let Some(session) = self.sessions.get(self.selected_session) else {
      self.set_error("no_wayland_session");
      return;
    };
    let username = user.username.clone();
    let login = LoginRequest {
      session_uid: user.uid,
      session: session.clone(),
      theme: self.theme_name.clone(),
      accent: self.theme_accent.clone(),
    };
    // PAM asks for the password only after CreateSession. The worker answers
    // that first secret prompt with the typed password itself.
    let typed_password = std::mem::take(&mut self.password);
    let attempt = self.last_attempt.next();
    self.last_attempt = attempt;
    self.active_attempt = Some(attempt);
    self.pam_messages.clear();
    self.set_status(self.i18n.tr("starting_authentication"), StatusKind::Info);
    self.focus = Focus::Password;
    self.send_command(Command::Begin {
      attempt,
      username,
      login,
      initial_secret: (!typed_password.is_empty()).then_some(typed_password),
    });
  }

  fn send_command(&mut self, command: Command) {
    if self.commands.send(command).is_err() {
      self.end_attempt();
      self.set_error("internal_channel_unavailable");
    }
  }

  /// Gives up the current attempt, if there is one, so the account, the session
  /// or the password can change. Returns `false` when it is too late because
  /// the session is already starting.
  pub(super) fn cancel_attempt(&mut self) -> bool {
    let Some(attempt) = self.active_attempt else {
      return true;
    };
    if !self.control.cancel(attempt) {
      return false;
    }
    self.end_attempt();
    self.set_status(self.i18n.tr("authentication_cancelled"), StatusKind::Warn);
    self.send_command(Command::Cancel(attempt));
    true
  }

  /// Returns the form to its state before an attempt. The prompt is reset too:
  /// after a visible one, the next password would be shown as it is typed.
  fn end_attempt(&mut self) {
    self.active_attempt = None;
    self.waiting_for_prompt = false;
    self.password.clear();
    self.prompt = password_prompt();
  }

  /// Drains all currently available worker events without blocking rendering.
  pub fn poll_events(&mut self) {
    while let Ok(event) = self.events.try_recv() {
      self.handle_event(event);
    }
  }

  /// Applies one worker event to the visible login state.
  pub(super) fn handle_event(&mut self, AttemptEvent { attempt, event }: AttemptEvent) {
    // The worker can have sent it just before the attempt was cancelled.
    if self.active_attempt != Some(attempt) {
      return;
    }
    match event {
      Event::AuthMessage(prompt) => {
        self.prompt = prompt;
        self.waiting_for_prompt = true;
        self.focus = Focus::Password;
        // Messages such as a locked account come before the prompt and stay.
        if self.pam_messages.is_empty() {
          self.status = None;
        }
      }
      Event::PamMessage { text, is_error } => {
        // Authentication messages are normalized at the UI boundary so backend
        // wording does not leak into the rest of the state machine.
        let text = i18n::auth_message(&self.i18n, &text);
        if !text.is_empty() && !self.pam_messages.contains(&text) {
          self.pam_messages.push(text);
        }
        let kind = if is_error {
          StatusKind::Error
        } else {
          StatusKind::Warn
        };
        self.set_status(self.pam_messages.join(" "), kind);
      }
      Event::LoginFailed(message) | Event::AuthFailed(message) => {
        self.end_attempt();
        let result = if message.is_empty() {
          self.i18n.tr("authentication_failed")
        } else {
          i18n::auth_message(&self.i18n, &message)
        };
        // The reason goes first: the status box has a single line.
        let mut messages = std::mem::take(&mut self.pam_messages);
        messages.push(result);
        self.set_status(messages.join(" "), StatusKind::Error);
      }
      Event::AuthPromptUnavailable => {
        self.end_attempt();
        self.set_error("no_active_auth_prompt");
      }
      Event::GreeterUnavailable => {
        self.end_attempt();
        self.set_error("login_service_unavailable");
      }
      Event::SessionStarting => {
        self.set_status(self.i18n.tr("starting_session"), StatusKind::Info);
        self.waiting_for_prompt = false;
      }
      Event::SessionStarted => {
        self.set_status(self.i18n.tr("session_started"), StatusKind::Success);
        self.active_attempt = None;
        // Keep Kitty and the greeter compositor alive under the mapped overlay
        // until greetd sends SIGTERM. Returning here would restore the terminal
        // and create the visible gap this handoff prevents.
        self.handoff_active = true;
      }
    }
  }

  /// Displays an initial state error when discovery found no usable choices.
  pub(super) fn set_empty_state(&mut self) {
    if self.users.is_empty() {
      self.set_error("no_local_login_users");
    } else if self.sessions.is_empty() {
      self.set_error("no_wayland_sessions");
    }
  }

  /// Tells the administrator that `greeter.toml` was ignored, unless something
  /// that prevents the login is already on the status line.
  pub fn warn_invalid_config(&mut self) {
    if self.status.is_none() {
      self.set_status(self.i18n.tr("config_invalid"), StatusKind::Warn);
    }
  }

  /// Translates a catalog key into an error status.
  pub(super) fn set_error(&mut self, key: &str) {
    self.set_status(self.i18n.tr(key), StatusKind::Error);
  }

  /// Stores a status message together with its semantic severity.
  pub(super) fn set_status(&mut self, text: String, kind: StatusKind) {
    self.status = Some((text, kind));
  }
}
