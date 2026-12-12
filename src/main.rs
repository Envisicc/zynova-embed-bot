use axum::{routing::get, Router};
use dotenv::dotenv;
use serenity::{
    async_trait,
    builder::{
        CreateActionRow, CreateEmbed, CreateEmbedFooter, CreateInputText,
        CreateInteractionResponse, CreateInteractionResponseMessage, CreateModal,
    },
    model::{
        application::{command::Command, interaction::Interaction},
        gateway::Ready,
        Timestamp,
    },
    prelude::*,
};
use std::env;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("✅ Logged in as {}", ready.user.name);

        // Register the /changelog slash command globally
        let _ = Command::create_global_application_command(&ctx.http, |command| {
            command
                .name("changelog")
                .description("Create a professional Zynova changelog embed")
        })
        .await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        // 1. Handle Slash Command (Show the Modal Form)
        if let Interaction::ApplicationCommand(command) = &interaction {
            if command.data.name == "changelog" {
                let modal = CreateModal::new("changelog_modal", "Zynova Changelog Builder")
                    .components(vec![
                        CreateActionRow::InputText(
                            CreateInputText::new(serenity::builder::InputTextStyle::Short, "Version / Title", "title_input")
                                .placeholder("[ZYNOVA] 1.1.8")
                                .required(true),
                        ),
                        CreateActionRow::InputText(
                            CreateInputText::new(serenity::builder::InputTextStyle::Paragraph, "Changes", "changes_input")
                                .placeholder("+ Updated latest version\n+ Fixed datamodel issues\n+ New Injector")
                                .required(true),
                        ),
                        CreateActionRow::InputText(
                            CreateInputText::new(serenity::builder::InputTextStyle::Short, "Color (Hex)", "color_input")
                                .placeholder("#00FF00")
                                .required(false),
                        ),
                    ]);

                let _ = command
                    .create_response(&ctx.http, CreateInteractionResponse::Modal(modal))
                    .await;
            }
        } 
        // 2. Handle Modal Submission (Create the Embed)
        else if let Interaction::Modal(modal) = &interaction {
            if modal.data.custom_id == "changelog_modal" {
                let mut title = String::from("Changelog");
                let mut changes = String::new();
                let mut color_hex = String::from("#5865F2"); // Default Discord blurple

                // Extract inputs from the form
                for row in &modal.data.components {
                    for input in &row.components {
                        match input.custom_id.as_str() {
                            "title_input" => title = input.value.clone().unwrap_or_default(),
                            "changes_input" => changes = input.value.clone().unwrap_or_default(),
                            "color_input" => {
                                let val = input.value.clone().unwrap_or_default();
                                // Check if valid hex code (starts with # and is 7 chars long)
                                if val.starts_with('#') && val.len() == 7 {
                                    color_hex = val;
                                }
                            }
                            _ => {}
                        }
                    }
                }

                // Format the description: Replace "+ " and "\n+" with a bullet point "• "
                let formatted_desc = changes.replace("+ ", "• ").replace("\n+", "\n•");
                
                // Convert hex string to u32 integer for Serenity
                let color_int = u32::from_str_radix(color_hex.trim_start_matches('#'), 16).unwrap_or(0x5865F2);

                // Build the Embed
                let embed = CreateEmbed::new()
                    .title(title)
                    .description(formatted_desc)
                    .color(color_int)
                    .footer(CreateEmbedFooter::new("Zynova Development"))
                    .timestamp(Timestamp::now());

                let response = CreateInteractionResponse::Message(
                    CreateInteractionResponseMessage::new().embed(embed),
                );

                let _ = modal.create_response(&ctx.http, response).await;
            }
        }
    }
}

#[tokio::main]
async fn main() {
    // Load .env file if it exists (for local testing)
    dotenv().ok();

    // Start the Dummy Web Server for UptimeRobot & Render
    tokio::spawn(async move {
        let app = Router::new().route("/", get(|| async { "Zynova Bot is alive and well!" }));
        
        // Render provides a PORT env variable. Default to 10000.
        let port = env::var("PORT").unwrap_or_else(|_| "10000".to_string());
        let addr = format!("0.0.0.0:{}", port);
        
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
        println!("🌐 Web server listening on http://{}", addr);
        
        axum::serve(listener, app).await.unwrap();
    });

    // Start the Discord Bot
    let token = env::var("DISCORD_TOKEN").expect("❌ Missing DISCORD_TOKEN in environment variables");
    let intents = GatewayIntents::GUILDS;
    
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("❌ Error creating Discord client");

    println!("🤖 Starting Zynova Discord Bot...");
    if let Err(why) = client.start().await {
        println!("❌ Client error: {:?}", why);
    }
          }
