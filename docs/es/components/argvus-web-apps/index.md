# ARGVUS Web Apps

Abre Web Apps desde el lanzador o con uno de los comandos siguientes. Introduce un nombre y una URL HTTP o HTTPS. Puedes buscar, abrir, editar o eliminar las aplicaciones guardadas.

Elija GTK o TUI para Web Apps en el Centro de control con el comando siguiente.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

La selección automática prefiere el navegador predeterminado compatible y recurre a otro instalado si hace falta. El icono puede venir del sitio, de un archivo, de una URL de imagen o del tema. El perfil compartido conserva la sesión del navegador. El aislado separa cookies y ajustes. El borrado de sus datos requiere confirmación independiente.

[English reference](../../../en/components/argvus-web-apps/index.md)
