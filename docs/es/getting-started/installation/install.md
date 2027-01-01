---
title: Instalar ARGVUS
description: Instalar, actualizar, eliminar y configurar ARGVUS.
---
ARGVUS se distribuye como un paquete de Arch Linux a través del repositorio de paquetes de OrbitBits firmado (packages.orbitbits.com).

## Antes de instalar

Habilite el repositorio oficial de Arch Linux `multilib` antes de instalar ARGVUS. Edite `/etc/pacman.conf` y descomente tanto la sección `[multilib]` como su línea `Include`:

```ini
[multilib]
Include = /etc/pacman.d/mirrorlist
```
Luego sincroniza las bases de datos de paquetes y realiza una actualización completa del sistema:

```sh
sudo pacman -Syu
```
El instalador rápido configura el repositorio OrbitBits, pero no habilita `multilib` por ti.

## Instalación rápida

En una instalación nueva de Arch Linux, puedes instalar ARGVUS directamente desde un TTY sin instalar primero otro entorno de escritorio.

Ejecuta:

```sh
curl -fsSL https://argvus.orbitbits.com/install.sh | sh
```
El instalador:

1. Descarga la clave de firma de OrbitBits, verifica su huella digital, la importa y la firma localmente.
2. Configura el repositorio de paquetes de OrbitBits.
3. Actualiza la base de datos de paquetes.
4. Instala el paquete `argvus` y sus dependencias.

Después de la instalación, cierra sesión y selecciona **ARGVUS** desde tu gestor de inicio de sesión.

> **Nota:** El instalador rápido requiere `curl`, `sudo` y las herramientas estándar de gestión de paquetes de Arch Linux.

## Configurar solo el repositorio

Para configurar el repositorio de paquetes de OrbitBits sin instalar el escritorio, ejecuta:

```sh
curl -fsSL https://argvus.orbitbits.com/repo-install.sh | sh
```
Instale ARGVUS manualmente después:

```sh
sudo pacman -Syu argvus
```
## Instalación manual

Si prefieres configurar el repositorio paso a paso, usa los siguientes comandos.

### 1. Descargar la clave de firma del repositorio

```sh
curl -fsSLo /tmp/orbitbits.gpg https://packages.orbitbits.com/keys/orbitbits.gpg
```
### 2. Importar la clave de firma

```sh
sudo pacman-key --add /tmp/orbitbits.gpg
```
### 3. Firmar la clave localmente

El primer comando muestra la huella digital de la clave. Antes de firmarla, confirme que es `DE28 149E 82A4 6E51 82C4 2E71 6FC4 9061 3020 3368`.

```sh
pacman-key --finger DE28149E82A46E5182C42E716FC4906130203368
sudo pacman-key --lsign-key DE28149E82A46E5182C42E716FC4906130203368
```
### 4. Configurar el repositorio OrbitBits

```sh
curl -fsSL https://packages.orbitbits.com/arch/orbitbits.conf \
  | sudo tee /etc/pacman.d/orbitbits.conf
```
Agregue la configuración del repositorio a `/etc/pacman.conf`:

```sh
echo "Include = /etc/pacman.d/orbitbits.conf" \
  | sudo tee -a /etc/pacman.conf
```
La configuración del repositorio agrega el repositorio `[orbitbits]`, donde se publican los paquetes ARGVUS, con `SigLevel = Required`. Pacman acepta paquetes solo cuando sus firmas son válidas y están confiadas por el llavero local.

### 5. Instalar ARGVUS

```sh
sudo pacman -Syu argvus
```
Después de la instalación, cierra sesión y selecciona **ARGVUS** desde tu gestor de pantalla.

## Actualización

Actualiza ARGVUS junto con el resto de Arch Linux:

```sh
sudo pacman -Syu
```
Para actualizar solo el paquete ARGVUS:

```sh
sudo pacman -S argvus
```

> **Recomendación:** Arch Linux generalmente recomienda una actualización completa del sistema con `sudo pacman -Syu` en lugar de actualizar paquetes individuales.

## Eliminar ARGVUS

Elimine ARGVUS mientras mantiene las dependencias que todavía son necesarias por otros paquetes instalados:

```sh
sudo pacman -R argvus
```
Elimine ARGVUS y las dependencias que ya no son requeridas por ningún paquete instalado:

```sh
sudo pacman -Rns argvus
```
### Eliminar el repositorio OrbitBits

Si también desea eliminar el repositorio de paquetes OrbitBits, elimine su configuración. Otros paquetes instalados desde este repositorio, no solo ARGVUS, también dejarán de recibir actualizaciones:

```sh
sudo rm /etc/pacman.d/orbitbits.conf
```
Luego elimine la línea correspondiente de `/etc/pacman.conf`:

```text
Include = /etc/pacman.d/orbitbits.conf
```
Puedes editar el archivo con:

```sh
sudo nano /etc/pacman.conf
```
### Eliminar la clave de firma

Para eliminar la clave de firma del repositorio OrbitBits del llavero de pacman, ejecute:

```sh
sudo pacman-key --delete DE28149E82A46E5182C42E716FC4906130203368
```

> **Advertencia:** Elimine esta clave solo cuando también esté eliminando el repositorio OrbitBits. Otros paquetes OrbitBits pueden seguir necesitándola.

## Configuración de usuario

La instalación del paquete no escribe la configuración en `$HOME`. ARGVUS lee los valores predeterminados del paquete desde `/usr/share/argvus` y funciona sin copiarlos en su directorio personal.

La configuración en tiempo de ejecución sigue esta prioridad general:

```text
~/.config/argvus/data/generated/<app>  ->  ~/.config/argvus/data/<component>/<app>  ->  $XDG_CONFIG_HOME/<app>  ->  /usr/share/argvus/<app>  ->  upstream defaults
```
`argvus-config` es el único componente que escribe `~/.config/argvus/data/generated/`, y esa proyección es la capa activa: una copia administrada o nativa solo tiene efecto mientras el archivo generado correspondiente esté ausente.

La configuración administrada por ARGVUS se encuentra bajo `~/.config/argvus/`. Una anulación opcional `$XDG_CONFIG_HOME/<app>` permanece disponible para aplicaciones que admiten una configuración de usuario nativa.

El despachador `argvus --setup` es opcional y es para anulaciones manuales explícitas, no para recuperación. Si se elimina `~/.config/argvus`, `SUPER + SHIFT + R` recrea el perfil canónico y el estado de ejecución generado a través del proceso normal de recarga.

```sh
argvus --setup --copy foot-tui
argvus --setup --copy kitty-tui
argvus --setup --copy-all
```
`--copy-all` es una lista de permitidos explícita de los archivos de perfil TUI compatibles; no clona `/usr/share/argvus` y no copia scripts, servicios, recursos, archivos generados o `config.json`. Ejecute `argvus --setup --help` para ver las opciones actuales. Una vez copiados, los archivos se convierten en sobrescrituras propiedad del usuario y las actualizaciones del paquete no los reemplazan.

Para reemplazar una configuración copiada existente, use `--force`. ARGVUS crea una copia de seguridad con marca de tiempo antes de reemplazarla:

```sh
argvus --setup --copy <app> --force
```
## Anulaciones de usuario de Hyprland

Para la guía completa de anulaciones de Hyprland, incluyendo la diferencia entre una configuración nativa completa y fragmentos incrementales ARGVUS, consulte [Hyprland overrides](/docs/argvus-hyprland/hyprland-overrides/).

```sh
mkdir -p ~/.config/argvus/data/hypr
nano ~/.config/argvus/data/hypr/user.lua
```
### Respaldo para máquina virtual

ARGVUS detecta una máquina virtual con `systemd-detect-virt --vm` y elige el renderizador según la GPU que expone la máquina virtual. El renderizado por software solo se usa cuando la máquina virtual no tiene aceleración 3D. Consulte [Máquinas virtuales](/docs/user-guide/virtual-machines/).

Si la elección automática no funciona en su máquina virtual, defina `ARGVUS_VM_RENDERING` en `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

Los valores son `auto` (predeterminado), `software` y `hardware`. Reinicie la máquina para que la pantalla de inicio de sesión y la sesión lean el valor.

Verifique el resultado con:

```sh
argvus virtualization environment
```

En una máquina virtual, la salida incluye `ARGVUS_VM_RENDERER=software` o `ARGVUS_VM_RENDERER=hardware`.
