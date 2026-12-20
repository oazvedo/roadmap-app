use time::Date;

use super::ErroPedidoRoadmap;
use super::texto::limpar;

const MINIMO_CARGO_ALVO: usize = 3;
const MAXIMO_CARGO: usize = 120;
const MAXIMO_ANOS: u8 = 50;
const MAXIMO_ITENS_STACK: usize = 20;
const MAXIMO_ITEM_STACK: usize = 120;
const MAXIMO_HORAS: u8 = 60;
const MAXIMO_OBJETIVOS: usize = 2000;

pub struct EntradaPedidoRoadmap<'a> {
    pub cargo_atual: &'a str,
    pub cargo_alvo: &'a str,
    pub anos_experiencia: Option<u8>,
    pub stack: &'a [String],
    pub horas_por_semana: Option<u8>,
    pub prazo: Option<Date>,
    pub objetivos: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoRoadmap {
    cargo_atual: String,
    cargo_alvo: String,
    anos_experiencia: Option<u8>,
    stack: Vec<String>,
    horas_por_semana: Option<u8>,
    prazo: Option<Date>,
    objetivos: Option<String>,
}

impl PedidoRoadmap {
    pub fn new(entrada: EntradaPedidoRoadmap, hoje: Date) -> Result<Self, ErroPedidoRoadmap> {
        let Some(cargo_atual) = limpar(entrada.cargo_atual, MAXIMO_CARGO) else {
            return Err(ErroPedidoRoadmap::CargoAtualInvalido);
        };
        let cargo_alvo = validar_cargo_alvo(entrada.cargo_alvo)?;
        if entrada.anos_experiencia.is_some_and(|anos| anos > MAXIMO_ANOS) {
            return Err(ErroPedidoRoadmap::ExperienciaInvalida);
        }
        if let Some(horas) = entrada.horas_por_semana
            && !(1..=MAXIMO_HORAS).contains(&horas)
        {
            return Err(ErroPedidoRoadmap::HorasInvalidas);
        }
        if entrada.prazo.is_some_and(|prazo| prazo <= hoje) {
            return Err(ErroPedidoRoadmap::PrazoInvalido);
        }

        Ok(Self {
            cargo_atual,
            cargo_alvo,
            anos_experiencia: entrada.anos_experiencia,
            stack: validar_stack(entrada.stack)?,
            horas_por_semana: entrada.horas_por_semana,
            prazo: entrada.prazo,
            objetivos: validar_objetivos(entrada.objetivos)?,
        })
    }

    pub fn cargo_atual(&self) -> &str {
        &self.cargo_atual
    }

    pub fn cargo_alvo(&self) -> &str {
        &self.cargo_alvo
    }

    pub fn anos_experiencia(&self) -> Option<u8> {
        self.anos_experiencia
    }

    pub fn stack(&self) -> &[String] {
        &self.stack
    }

    pub fn horas_por_semana(&self) -> Option<u8> {
        self.horas_por_semana
    }

    pub fn prazo(&self) -> Option<Date> {
        self.prazo
    }

    pub fn objetivos(&self) -> Option<&str> {
        self.objetivos.as_deref()
    }
}

fn validar_cargo_alvo(texto: &str) -> Result<String, ErroPedidoRoadmap> {
    if texto.trim().is_empty() {
        return Err(ErroPedidoRoadmap::CargoAlvoVazio);
    }
    match limpar(texto, MAXIMO_CARGO) {
        Some(cargo) if cargo.chars().count() >= MINIMO_CARGO_ALVO => Ok(cargo),
        _ => Err(ErroPedidoRoadmap::CargoAlvoInvalido),
    }
}

fn validar_stack(itens: &[String]) -> Result<Vec<String>, ErroPedidoRoadmap> {
    let mut stack = Vec::new();
    for item in itens {
        if item.trim().is_empty() {
            continue;
        }
        let Some(item) = limpar(item, MAXIMO_ITEM_STACK) else {
            return Err(ErroPedidoRoadmap::StackInvalida);
        };
        stack.push(item);
    }
    if stack.len() > MAXIMO_ITENS_STACK {
        return Err(ErroPedidoRoadmap::StackInvalida);
    }
    Ok(stack)
}

fn validar_objetivos(objetivos: Option<&str>) -> Result<Option<String>, ErroPedidoRoadmap> {
    let Some(texto) = objetivos.filter(|texto| !texto.trim().is_empty()) else {
        return Ok(None);
    };
    match limpar(texto, MAXIMO_OBJETIVOS) {
        Some(texto) => Ok(Some(texto)),
        None => Err(ErroPedidoRoadmap::ObjetivosLongos),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const HOJE: Date = time::macros::date!(2026 - 12 - 20);

    fn entrada() -> EntradaPedidoRoadmap<'static> {
        EntradaPedidoRoadmap {
            cargo_atual: "Desenvolvedor Pleno",
            cargo_alvo: " Tech Lead ",
            anos_experiencia: None,
            stack: &[],
            horas_por_semana: None,
            prazo: None,
            objetivos: Some("  "),
        }
    }

    fn erro(entrada: EntradaPedidoRoadmap) -> ErroPedidoRoadmap {
        PedidoRoadmap::new(entrada, HOJE).unwrap_err()
    }

    #[test]
    fn aceita_so_os_obrigatorios_e_limpa_os_textos() {
        let pedido = PedidoRoadmap::new(entrada(), HOJE).unwrap();

        assert_eq!(pedido.cargo_alvo(), "Tech Lead");
        assert_eq!(pedido.objetivos(), None);
    }

    #[test]
    fn ca_03_2_cargo_alvo_vazio_ou_fora_do_tamanho() {
        let longo = "a".repeat(121);
        let vazio = EntradaPedidoRoadmap {
            cargo_alvo: "  ",
            ..entrada()
        };
        let curto = EntradaPedidoRoadmap {
            cargo_alvo: "QA",
            ..entrada()
        };
        let comprido = EntradaPedidoRoadmap {
            cargo_alvo: &longo,
            ..entrada()
        };

        assert_eq!(erro(vazio), ErroPedidoRoadmap::CargoAlvoVazio);
        assert_eq!(erro(curto), ErroPedidoRoadmap::CargoAlvoInvalido);
        assert_eq!(erro(comprido), ErroPedidoRoadmap::CargoAlvoInvalido);
    }

    #[test]
    fn recusa_cargo_atual_experiencia_e_stack_fora_do_limite() {
        let muitos = vec!["Rust".to_string(); 21];
        let sem_cargo = EntradaPedidoRoadmap {
            cargo_atual: "",
            ..entrada()
        };
        let experiente = EntradaPedidoRoadmap {
            anos_experiencia: Some(51),
            ..entrada()
        };
        let stack = EntradaPedidoRoadmap {
            stack: &muitos,
            ..entrada()
        };

        assert_eq!(erro(sem_cargo), ErroPedidoRoadmap::CargoAtualInvalido);
        assert_eq!(erro(experiente), ErroPedidoRoadmap::ExperienciaInvalida);
        assert_eq!(erro(stack), ErroPedidoRoadmap::StackInvalida);
    }

    #[test]
    fn recusa_horas_prazo_e_objetivos_fora_do_limite() {
        let objetivos = "a".repeat(2001);
        let sem_horas = EntradaPedidoRoadmap {
            horas_por_semana: Some(0),
            ..entrada()
        };
        let prazo = EntradaPedidoRoadmap {
            prazo: Some(HOJE),
            ..entrada()
        };
        let longos = EntradaPedidoRoadmap {
            objetivos: Some(&objetivos),
            ..entrada()
        };

        assert_eq!(erro(sem_horas), ErroPedidoRoadmap::HorasInvalidas);
        assert_eq!(erro(prazo), ErroPedidoRoadmap::PrazoInvalido);
        assert_eq!(erro(longos), ErroPedidoRoadmap::ObjetivosLongos);
    }
}
