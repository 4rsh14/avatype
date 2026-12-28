# Resolução de problemas

**O download do modelo falha**
Verifique a ligação e tente novamente — os downloads retomam de onde
pararam e são verificados por checksum. Atrás de um proxy, defina `HTTPS_PROXY`.
Alternativa offline: copie os arquivos `.gz` de
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` para outra
máquina e instale-os localmente; os checksums em `models/manifest.json`
têm de corresponder.

**`avatype doctor` diz MISSING**
Execute `avatype download-model`. O diretório de modelos que ele imprime é onde
os arquivos têm de estar (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**O atalho não faz nada no Linux**
Provavelmente você está no Wayland. Associe um atalho do compositor a
`avatype-desktop --toggle`. No X11, verifique se nada mais é dono do Alt+Space.

**O texto não é inserido**
Alguns aplicativos/compositores bloqueiam a entrada sintética. O AvaType recorre à
área de transferência + colar; se isso também estiver bloqueado, copie da janela do aplicativo
ou do histórico. No macOS, conceda a permissão de Acessibilidade.

**Idioma errado no modo auto**
Clipes muito curtos são difíceis de identificar. Fale uma frase completa, ou escolha
فارسی / English explicitamente.

**O teclado Android não aparece**
Ative o AvaType em Configurações → Idiomas e entrada → Teclado no ecrã,
depois troque de teclado com a tecla globo. Abra primeiro o aplicativo AvaType uma vez
para o modelo ser baixado.

**O teclado iOS não consegue gravar**
Correto — a Apple não permite que as extensões de teclado usem o
microfone. Grave no aplicativo AvaType e depois insira a partir do teclado.
Ative "Permitir acesso total" para a passagem funcionar.

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._
