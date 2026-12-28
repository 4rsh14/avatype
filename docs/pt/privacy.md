# Privacidade

Para onde vai a sua voz? **Para lugar nenhum.**

- O reconhecimento funciona inteiramente no seu dispositivo (TinyASR, CPU).
- A única atividade de rede padrão é o download único do modelo
  (36.6 MB para fa/en) a partir do Hugging Face, verificado por SHA-256.
  Depois disso, o AvaType funciona totalmente offline.
- Sem conta, sem nuvem, sem chave de API, sem assinatura, sem telemetria,
  sem análises, sem anúncios.
- As gravações são mantidas em memória durante o ditado e **não** são
  persistidas por padrão.
- As configurações, o dicionário personalizado e o histórico de transcrições são arquivos
  JSON locais que você pode inspecionar e apagar. O histórico pode ser desligado
  e limpo no aplicativo.
- As permissões são pedidas apenas para o que fazem: microfone para o
  ditado, acessibilidade (macOS) para a inserção de texto, acesso total
  (teclado iOS) para a passagem de texto pelo App Group.

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._
