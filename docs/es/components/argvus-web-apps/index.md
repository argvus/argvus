# ARGVUS Web Apps

Abre Web Apps desde el lanzador o con uno de los comandos siguientes. Introduce un nombre y una URL HTTP o HTTPS. Puedes buscar, abrir, editar o eliminar las aplicaciones guardadas.

Elija GTK o TUI para Web Apps en el Centro de control con el comando siguiente.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

En la TUI, la ventana tiene un campo de búsqueda, una lista de aplicaciones y un panel de detalles. El panel muestra el nombre, la URL, el navegador, el perfil y el origen del icono. Sus botones son Abrir, Nuevo, Editar y Eliminar. Tab y Shift+Tab mueven el foco entre la lista y los botones. Intro ejecuta el botón enfocado; desde la lista, abre la aplicación seleccionada, o crea una si no hay ninguna. Arriba y Abajo seleccionan una aplicación, y la rueda del ratón desplaza la lista. En un formulario, Tab, Arriba y Abajo recorren los campos y los botones Guardar y Cancelar. Intro edita un campo de texto o pasa a la siguiente opción de un campo con opciones. Izquierda y Derecha cambian un campo con opciones. En la lista, Ctrl+N crea, Ctrl+E edita y Ctrl+Delete elimina. En un formulario, Ctrl+S guarda. Esc cierra la aplicación o sale del formulario. El ratón puede hacer clic en filas, campos y botones.

La selección automática prefiere el navegador predeterminado compatible y recurre a otro instalado si hace falta. El icono puede venir del sitio, de un archivo, de una URL de imagen o del tema. El perfil compartido conserva la sesión del navegador. El aislado separa cookies y ajustes. El borrado de sus datos requiere confirmación independiente.

[English reference](../../../en/components/argvus-web-apps/index.md)
