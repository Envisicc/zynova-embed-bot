use axum::{routing::get, Router};
use dotenv::dotenv;
use serenity::{
    async_trait,
    builder::{
        CreateActionRow, CreateCommand, CreateEmbed, CreateEmbedFooter, CreateInputText,
        CreateInteractionResponse, CreateInteractionResponseMessage, CreateModal,
    },
    model::{
        application::{
            ActionRowComponent, Command, InputTextStyle, Interaction,
        },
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

        let changelog_cmd = CreateCommand::new("changelog")
            .description("Create a professional Zynova changelog embed");

        let _ = Command::set_global_commands(&ctx.http, vec![changelog_cmd]).await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        // 1. Handle Slash Command (Show the Modal Form)
        if let Interaction::Command(command) = &interaction {
            if command.data.name == "changelog" {
                let modal = CreateModal::new("changelog_modal", "Zynova Changelog Builder")
                    .components(vec![
                        CreateActionRow::InputText(
                            CreateInputText::new(InputTextStyle::Short, "Version / Title", "title_input")
                                .placeholder("[ZYNOVA] 1.1.8")
                                .required(true),
                        ),
                        CreateActionRow::InputText(
                            CreateInputText::new(InputTextStyle::Paragraph, "Changes", "changes_input")
                                .placeholder("+ Updated latest version\n+ Fixed datamodel issues\n+ New Injector")
                                .required(true),
                        ),
                        CreateActionRow::InputText(
                            CreateInputText::new(InputTextStyle::Short, "Color (Hex)", "color_input")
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

                for row in &modal.data.components {
                    for component in &row.components {
                        if let ActionRowComponent::InputText(input) = component {
                            match input.custom_id.as_str() {
                                "title_input" => title = input.value.clone().unwrap_or_default(),
                                "changes_input" => changes = input.value.clone().unwrap_or_default(),
                                "color_input" => {
                                    let val = input.value.clone().unwrap_or_default();
                                    if val.starts_with('#') && val.len() == 7 {
                                        color_hex = val;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }

                let formatted_desc = changes.replace("+ ", "• ").replace("\n+", "\n•");
                let color_int = u32::from_str_radix(color_hex.trim_start_matches('#'), 16).unwrap_or(0x5865F2);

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

    async fn guild_create(&self, ctx: Context, guild: serenity::model::guild::Guild, _is_new: Option<bool>) {
        let allowed_guild = env::var("ALLOWED_GUILD_ID").unwrap_or_default();
        
        if guild.id.to_string() != allowed_guild {
            println!("⚠️ Bot was added to an unauthorized server ({}). Leaving...", guild.id);
            
            let http = ctx.http.clone();
            let owner_id = guild.owner_id;
            let http_clone = http.clone();
            
            tokio::spawn(async move {
                if let Ok(dm) = owner_id.create_dm_channel(&http_clone).await {
                    let _ = dm.say(&http_clone, "This is a private bot for Zynova Development. You are not authorized to use it. Goodbye.").await;
                }
            });

            let _ = guild.leave(&http).await;
        } else {
            println!("✅ Bot successfully joined the authorized server: {}", guild.name);
        }
    }
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    // 1. Start the Dummy Web Server for UptimeRobot & Render
    tokio::spawn(async move {
        let app = Router::new().route("/", get(|| async { "Zynova Bot is alive and well!" }));
        let port = env::var("PORT").unwrap_or_else(|_| "10000".to_string());
        let addr = format!("0.0.0.0:{}", port);
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
        println!("🌐 Web server listening on http://{}", addr);
        axum::serve(listener, app).await.unwrap();
    });

    // 2. Check the Token explicitly
    let token = match env::var("DISCORD_TOKEN") {
        Ok(t) => t,
        Err(_) => {
            println!("❌ ERROR: DISCORD_TOKEN is missing from Render environment variables!");
            return;
        }
    };

    // 3. Check the Allowed Guild ID explicitly
    let allowed_guild = match env::var("ALLOWED_GUILD_ID") {
        Ok(g) => g,
        Err(_) => {
            println!("⚠️ WARNING: ALLOWED_GUILD_ID is missing! The bot will leave every server it joins.");
            String::new()
        }
    };
    
    println!("🤖 Starting Zynova Discord Bot...");
    println!("Allowed Guild ID set to: '{}'", allowed_guild);

    let intents = GatewayIntents::GUILDS;
    
    // 4. Catch the Client Builder Error
    let mut client = match Client::builder(&token, intents).event_handler(Handler).await {
        Ok(c) => c,
        Err(e) => {
            println!("❌ ERROR: Failed to create Discord client. Is your token valid? Error: {:?}", e);
            return;
        }
    };

    println!("✅ Client built successfully. Connecting to Gateway...");
    if let Err(why) = client.start().await {
        println!("❌ Client error: {:?}", why);
    }
                }
