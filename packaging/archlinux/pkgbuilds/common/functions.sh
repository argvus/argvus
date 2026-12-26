#!/usr/bin/env bash
# shellcheck shell=bash
# shellcheck disable=SC2154
# srcdir, pkgdir, pkgbase, pkgname and pkgver are supplied by makepkg.
#
# The argvus package builds one Cargo workspace and installs all of its products
# in one package: the public CLI and its data, the GTK 4 helpers (kept out of the
# command path) and the login greeter with its greetd files.

# Helpers and applications that are GTK 4 programs, installed in the private
# commands directory under their subcommand names (for example `argvus clock`).
# Cargo builds them as argvus-<name>; the installed file drops the prefix.
ARGVUS_GTK_COMMANDS=(
	calculator
	capture
	clock
	control-center
	focus
	removable-devices
	taskbar-calendar
	window-mode-menu
	theme-selector
	wallpapers
	layout-mode-selector
	keybindings
	ai-agents
	emoji-picker
)

arch_source_root() {
	printf '%s\n' "${srcdir}/${pkgbase}-${pkgver}"
}

# Where cargo writes release binaries: CARGO_TARGET_DIR when a local build sets it,
# otherwise the target directory inside the source tree.
arch_cargo_target_dir() {
	printf '%s\n' "${CARGO_TARGET_DIR:-$(arch_source_root)/target}"
}

arch_normalize_source_tree() {
	local expected="${srcdir}/${pkgbase}-${pkgver}"
	local -a roots=()

	while IFS= read -r -d '' root; do
		roots+=("$root")
	done < <(find "$srcdir" -mindepth 1 -maxdepth 1 -type d -print0)

	if (( ${#roots[@]} != 1 )); then
		printf 'error: expected exactly one extracted source directory in %s\n' "$srcdir" >&2
		return 1
	fi

	if [[ "${roots[0]}" != "$expected" ]]; then
		[[ ! -e "$expected" ]] || {
			printf 'error: source destination already exists: %s\n' "$expected" >&2
			return 1
		}
		mv -- "${roots[0]}" "$expected"
	fi
}

arch_build_argvus_workspace() {
	local source_root
	source_root="${1:-$(arch_source_root)}"
	cd -- "$source_root" || return 1

	cargo build --release --locked \
		-p argvus-cli \
		-p argvus-control-center \
		-p argvus-loading-theme \
		-p argvus-removable-devices \
		-p argvus-taskbar-calendar \
		-p argvus-window-mode-menu \
		-p argvus-keybindings \
		-p argvus-password-generator \
		-p argvus-ai-agents \
		-p argvus-emoji \
		-p argvus-theme-selector \
		-p argvus-wallpapers \
		-p argvus-accounts \
		-p argvus-du \
		-p argvus-focus \
		-p argvus-calculator \
		-p argvus-capture \
		-p argvus-lifecycle \
		-p argvus-clock

	# The greeter is a member of the root workspace, built with the compact
	# `greeter` profile, so its binaries land in target/greeter/ and not in release/.
	cargo build --profile greeter --locked \
		-p argvus-greeter \
		-p argvus-greeter-handoff
}

arch_check_argvus_workspace() {
	local source_root
	source_root="${1:-$(arch_source_root)}"
	cd -- "$source_root" || return 1

	test -x "$(arch_cargo_target_dir)/release/argvus" || return 1
	test -x "$(arch_cargo_target_dir)/release/argvus-lifecycle" || return 1
	# Packaging reuses the target directory across builds. Avoid reading stale
	# rustc incremental query data when compiling the package tests.
	CARGO_INCREMENTAL=0 cargo test --workspace --locked
}

# Installs the files of the package payload (`packaging/archlinux/src/`) at their
# system paths. The payload tree mirrors the installed root: `usr/` and `etc/`.
arch_install_payload() {
	local source_root
	source_root="$(arch_source_root)"

	cp -R --no-preserve=ownership "${source_root}/packaging/archlinux/src/usr/." "${pkgdir}/usr/"
	if [[ -d "${source_root}/packaging/archlinux/src/etc" ]]; then
		install -dm755 "${pkgdir}/etc"
		cp -R --no-preserve=ownership "${source_root}/packaging/archlinux/src/etc/." "${pkgdir}/etc/"
	fi

	# The taskbar calendar files are installed by arch_package_argvus_gtk. Removing
	# them from the payload first keeps each file installed from one source only.
	rm -rf -- "${pkgdir}/usr/lib/argvus/taskbar-calendar" \
		"${pkgdir}/usr/lib/systemd/user/argvus-taskbar-calendar.service" \
		"${pkgdir}/etc/argvus/taskbar/calendar"

	# The i18n QML module is imported from the Qt module path, not the ARGVUS data.
	install -dm755 "${pkgdir}/usr/lib/qt6/qml/org/argvus/i18n"
	install -Dm644 "${source_root}/packaging/archlinux/src/usr/share/argvus/qml/argvus-i18n/I18n.qml" \
		"${pkgdir}/usr/lib/qt6/qml/org/argvus/i18n/I18n.qml"
	install -Dm644 "${source_root}/packaging/archlinux/src/usr/share/argvus/qml/argvus-i18n/qmldir" \
		"${pkgdir}/usr/lib/qt6/qml/org/argvus/i18n/qmldir"
	rm -rf -- "${pkgdir}/usr/share/argvus/qml"

	# The system monitor reads its btop configuration from its own directory.
	install -Dm644 "${source_root}/packaging/archlinux/src/usr/share/argvus/system-monitor/config/btop/btop.conf" \
		"${pkgdir}/usr/share/argvus-system-monitor/btop/btop.conf"
}

# Catalog discovery and packaging share the same directory layout. Keeping the
# install loop here avoids an English/Portuguese-only payload after adding locales.
arch_install_catalogs() {
  local source_root locale_dir
  source_root="$(arch_source_root)"
  for locale_dir in "${source_root}/resources/locales/"*; do
    [[ -d "$locale_dir" && -f "$locale_dir/locale.json" ]] || continue
    install -dm755 "${pkgdir}/usr/share/argvus/i18n/${locale_dir##*/}"
    install -m644 "$locale_dir/"*.json "${pkgdir}/usr/share/argvus/i18n/${locale_dir##*/}/" || return 1
  done
}

arch_package_argvus() {
	local source_root
	source_root="$(arch_source_root)"

	install -Dm755 "$(arch_cargo_target_dir)/release/argvus" "${pkgdir}/usr/bin/argvus"
	install -Dm755 "$(arch_cargo_target_dir)/release/argvus-lifecycle" "${pkgdir}/usr/bin/argvus-lifecycle" || return 1
	arch_install_payload

  arch_install_catalogs || return 1

	# Account administration runs as root only through polkit (pkexec). It is a
	# private command and keeps the path that the polkit rule and the callers use.
	install -Dm755 "$(arch_cargo_target_dir)/release/argvus-accounts" \
		"${pkgdir}/usr/lib/argvus/commands/accounts"
	install -Dm755 "$(arch_cargo_target_dir)/release/argvus-du" \
		"${pkgdir}/usr/lib/argvus/commands/argvus-du"

	install -Dm755 "$(arch_cargo_target_dir)/release/argvus-password-generator" \
		"${pkgdir}/usr/lib/argvus/commands/password-generator" || return 1

	install -Dm644 "${source_root}/LICENSE" "${pkgdir}/usr/share/licenses/argvus/LICENSE"
	install -Dm644 "${source_root}/crates/argvus-emoji/data/LICENSE" "${pkgdir}/usr/share/licenses/argvus/UNICODE-LICENSE"
	install -Dm644 "${source_root}/crates/argvus-password-generator/data/ATTRIBUTION" "${pkgdir}/usr/share/licenses/argvus/EFF-WORDLISTS"
}

arch_package_argvus_gtk() {
	local source_root command
	source_root="$(arch_source_root)"

	install -dm755 "${pkgdir}/usr/lib/argvus/commands"
	for command in "${ARGVUS_GTK_COMMANDS[@]}"; do
		install -Dm755 "$(arch_cargo_target_dir)/release/argvus-${command}" \
			"${pkgdir}/usr/lib/argvus/commands/${command}"
	done

	# The loading overlay stays at the path the greeter and the session launch.
	install -Dm755 "$(arch_cargo_target_dir)/release/splash" \
		"${pkgdir}/usr/lib/argvus/loading-theme/splash"

	# Taskbar calendar: the Taskbar launcher, its configuration and its user unit.
	install -Dm755 "${source_root}/packaging/archlinux/src/usr/lib/argvus/taskbar-calendar/taskbar-launcher" \
		"${pkgdir}/usr/lib/argvus/taskbar-calendar/taskbar-launcher"
	install -Dm644 "${source_root}/packaging/archlinux/src/usr/lib/systemd/user/argvus-taskbar-calendar.service" \
		"${pkgdir}/usr/lib/systemd/user/argvus-taskbar-calendar.service"
	install -dm755 "${pkgdir}/etc/argvus/taskbar/calendar"
	install -m644 "${source_root}/packaging/archlinux/src/etc/argvus/taskbar/calendar/"*.toml \
		"${source_root}/packaging/archlinux/src/etc/argvus/taskbar/calendar/"*.css \
		"${pkgdir}/etc/argvus/taskbar/calendar/"

}

arch_package_argvus_greeter() {
	local source_root greeter
	source_root="$(arch_source_root)"
	greeter="${source_root}/crates/argvus-greeter"

	install -Dm755 "$(arch_cargo_target_dir)/greeter/argvus-greeter" \
		"${pkgdir}/usr/lib/argvus/commands/greeter"
	install -Dm755 "${greeter}/packaging/greetd/argvus-greeter-setup" \
		"${pkgdir}/usr/lib/argvus/commands/greeter-setup"
	install -Dm755 "${greeter}/packaging/greetd/argvus-greeter-session" \
		"${pkgdir}/usr/lib/argvus/commands/greeter-session"
	install -Dm755 "${greeter}/packaging/greetd/argvus-greeter-tui" \
		"${pkgdir}/usr/lib/argvus/commands/greeter-tui"
	install -Dm755 "$(arch_cargo_target_dir)/greeter/argvus-greeter-handoff" \
		"${pkgdir}/usr/lib/argvus/greeter/handoff"

	install -Dm644 "${greeter}/packaging/greetd/greeter.toml" "${pkgdir}/etc/argvus/greeter.toml"
	install -Dm644 "${greeter}/packaging/greetd/hyprland-argvus-greeter.conf" \
		"${pkgdir}/etc/argvus/hyprland-argvus-greeter.conf"
	install -Dm644 "${greeter}/packaging/greetd/hyprland-argvus-greeter.lua" \
		"${pkgdir}/etc/argvus/hyprland-argvus-greeter.lua"
	install -Dm644 "${greeter}/packaging/greetd/argvus-greeter-tmpfiles.conf" \
		"${pkgdir}/usr/lib/tmpfiles.d/argvus-greeter.conf"
	install -Dm644 "${greeter}/packaging/greetd/config.toml" \
		"${pkgdir}/usr/share/doc/argvus-greeter/greetd-config.toml"
	install -Dm644 "${greeter}/README.md" "${pkgdir}/usr/share/doc/argvus-greeter/README.md"
}
