use axum::{routing::get, Router};
use dotenv::dotenv;
use serenity::{
    async_trait,
    builder::{
        CreateActionRow, CreateCommand, CreateEmbed, CreateEmbedFooter, CreateInputText,
        CreateInteractionResponse, CreateInteractionResponseMessage, CreateModal,
    },
    model::{
        application::{command::Command, Interaction}, // Fixed import here!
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

        // Fixed for Serenity 0.12: Use CreateCommand and set_global_commands
        let changelog_cmd = CreateCommand::new("changelog")
            .description("Create a professional Zynova changelog embed");

        let _ = Command::set_global_commands(&ctx.http, vec![changelog_cmd]).await;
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

    // This triggers every time the bot joins a new server
    async fn guild_create(&self, ctx: Context, guild: serenity::model::guild::Guild, _is_new: Option<bool>) {
        // Get the allowed ID from the environment variables
        let allowed_guild = env::var("ALLOWED_GUILD_ID").unwrap_or_default();
        
        // If the ID doesn't match the Zynova server, leave immediately
        if guild.id.to_string() != allowed_guild {
            println!("⚠️ Bot was added to an unauthorized server ({}). Leaving...", guild.id);
            
            let _ = guild.owner_id.create_dm_channel(&ctx.http).await.map(|channel| async move {
                let _ = channel.say(&ctx.http, "This is a private bot for Zynova Development. You are not authorized to use it. Goodbye.").await;
            });

            // Actually leave the server
            let _ = guild.leave(&ctx.http).await;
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
