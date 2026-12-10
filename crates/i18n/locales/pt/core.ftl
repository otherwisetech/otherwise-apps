# catálogo
core.catalog.json = Não foi possível ler o catálogo: {detail}
core.catalog.schema = O catálogo usa o formato {n}, que esta versão não entende. Atualize o Otherwise Hub.
core.catalog.invalid = A entrada “{id}” do catálogo não é válida ({why}).
# arquivos compactados
core.archive.io = Não foi possível descompactar o download: {detail}
core.archive.format = O download não é um arquivo compactado válido: {detail}
core.archive.unsafe = O download foi recusado: “{path}” seria gravado fora da pasta do app.
core.archive.unsupported = Tipo de arquivo desconhecido: {name}
# instalação
core.install.io = Não foi possível gravar {path}: {detail}
core.install.no_payload = O download não contém o app onde esperado.
core.install.wrong_bundle = O download contém outro app ({found} em vez de {expected}); nada foi instalado.
core.install.not_writable = Sem permissão para instalar em {path}.
core.install.not_ours = {path} não é um local onde o Otherwise Hub instala este app; não foi tocado.
core.install.occupied = {path} pertence a outro app ({other}). O macOS trata como iguais nomes que só mudam nas maiúsculas, então instalar aqui o sobrescreveria. Nada foi instalado e esse app não foi tocado: atualize-o ou mova-o primeiro e tente de novo.
core.install.occupied_unknown = Já existe algo que não é este app em {path} (o macOS trata como iguais nomes que só mudam nas maiúsculas). Nada foi instalado e ele não foi tocado: mova-o ou renomeie-o e tente de novo.
core.install.trash = Não foi possível mover {path} para a lixeira: {detail}
# rede
core.net.rate_limited = O GitHub está limitando as solicitações agora; tente de novo em alguns minutos.
core.net.status = O servidor respondeu com o erro {code}.
core.net.transport = Erro de rede: {detail}
core.net.io = Não foi possível salvar o download: {detail}
core.net.too_large = O download é maior do que o esperado.
core.net.cancelled = Cancelado.
core.net.size = O download está incompleto ({got} de {want} bytes).
# verificação
core.verify.missing = O GitHub não publicou uma soma SHA-256 para este arquivo, então ele não pode ser verificado e não foi instalado.
core.verify.mismatch = O download não confere com a soma SHA-256 do GitHub (esperado {expected}…, recebido {actual}…). Ele foi apagado e nada foi instalado.
core.net.not_http = Apenas endereços http(s) são aceitos.

# trabalhos em segundo plano (Otherwise Helper)
core.background.sync = Atualizar assinaturas de calendário
core.background.upcoming = Próximos eventos
core.background.synced.one = {n} assinatura em dia
core.background.synced.other = {n} assinaturas em dia
core.background.sync_failed = Não foi possível atualizar {n} assinatura(s)
core.background.starts_at = Começa às {time}
core.background.next = Próximo: {title} · {when}
core.background.no_events = Nenhum evento nos próximos 7 dias
